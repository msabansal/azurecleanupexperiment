use anyhow::{Context, Result};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;

use crate::azure::discovery::ResourceDiscovery;
use crate::models::execution::ActionResult;
use crate::models::policy::{CleanupAction, PolicyDecision};

/// Trait for executing cleanup actions against Azure resources.
///
/// Contract: Dallas owns this trait; Parker consumes it; Hudson mocks it.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait CleanupExecutor: Send + Sync {
    /// Execute a single cleanup action.
    async fn execute(&self, decision: &PolicyDecision, dry_run: bool) -> Result<ActionResult>;

    /// Execute a batch of cleanup actions sequentially.
    async fn execute_batch(
        &self,
        decisions: &[PolicyDecision],
        dry_run: bool,
    ) -> Result<Vec<ActionResult>>;
}

/// Azure ARM-based cleanup executor.
///
/// Re-fetches resources before destructive actions and checks for delete locks
/// (design decisions #5, #9, #10 from the design review).
pub struct AzureCleanupExecutor {
    client: reqwest::Client,
    token: String,
    discovery: Arc<dyn ResourceDiscovery>,
}

/// Response shape for Azure management lock listing.
#[derive(serde::Deserialize)]
struct LockListResponse {
    value: Vec<LockEntry>,
}

#[derive(serde::Deserialize)]
struct LockEntry {
    properties: LockProperties,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct LockProperties {
    level: String,
}

impl AzureCleanupExecutor {
    pub fn new(token: String, discovery: Arc<dyn ResourceDiscovery>) -> Self {
        Self {
            client: reqwest::Client::new(),
            token,
            discovery,
        }
    }

    /// Check if resource has a CanNotDelete or ReadOnly lock.
    async fn has_delete_lock(&self, resource_id: &str) -> Result<bool> {
        let url = format!(
            "https://management.azure.com{resource_id}/providers/Microsoft.Authorization/locks?api-version=2016-09-01"
        );

        let resp = self
            .client
            .get(&url)
            .bearer_auth(&self.token)
            .send()
            .await
            .context("Failed to check resource locks")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("Lock check returned {status}: {text}");
        }

        let locks: LockListResponse =
            resp.json().await.context("Failed to parse locks response")?;
        Ok(locks
            .value
            .iter()
            .any(|l| l.properties.level == "CanNotDelete" || l.properties.level == "ReadOnly"))
    }

    /// Delete a resource via ARM. Handles 202 (accepted / LRO).
    async fn delete_resource(&self, resource_id: &str) -> Result<()> {
        let url = format!(
            "https://management.azure.com{resource_id}?api-version=2023-07-01"
        );

        let resp = self
            .client
            .delete(&url)
            .bearer_auth(&self.token)
            .send()
            .await
            .context("ARM delete request failed")?;

        let status = resp.status();
        match status.as_u16() {
            200 | 204 => Ok(()),
            202 => {
                if let Some(location) = resp.headers().get("Location") {
                    let poll_url = location.to_str().unwrap_or_default().to_string();
                    self.poll_lro(&poll_url).await?;
                }
                Ok(())
            }
            _ => {
                let text = resp.text().await.unwrap_or_default();
                anyhow::bail!("ARM delete returned {status}: {text}");
            }
        }
    }

    /// Poll a long-running operation until it completes.
    async fn poll_lro(&self, url: &str) -> Result<()> {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let resp = self
                .client
                .get(url)
                .bearer_auth(&self.token)
                .send()
                .await
                .context("LRO poll request failed")?;

            match resp.status().as_u16() {
                200 | 204 => return Ok(()),
                202 => continue,
                status => {
                    let text = resp.text().await.unwrap_or_default();
                    anyhow::bail!("LRO poll returned {status}: {text}");
                }
            }
        }
    }

    /// Deallocate a virtual machine.
    async fn deallocate_vm(&self, resource_id: &str) -> Result<()> {
        let url = format!(
            "https://management.azure.com{resource_id}/deallocate?api-version=2023-07-01"
        );

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.token)
            .send()
            .await
            .context("ARM deallocate request failed")?;

        let status = resp.status();
        match status.as_u16() {
            200 | 202 => {
                if status.as_u16() == 202 {
                    if let Some(location) = resp.headers().get("Location") {
                        let poll_url = location.to_str().unwrap_or_default().to_string();
                        self.poll_lro(&poll_url).await?;
                    }
                }
                Ok(())
            }
            _ => {
                let text = resp.text().await.unwrap_or_default();
                anyhow::bail!("ARM deallocate returned {status}: {text}");
            }
        }
    }

    /// Tag a resource via PATCH.
    async fn tag_resource(
        &self,
        resource_id: &str,
        tags: &HashMap<String, String>,
    ) -> Result<()> {
        let url = format!(
            "https://management.azure.com{resource_id}?api-version=2023-07-01"
        );

        let body = serde_json::json!({ "tags": tags });

        let resp = self
            .client
            .patch(&url)
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await
            .context("ARM tag request failed")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("ARM tag returned {status}: {text}");
        }
        Ok(())
    }
}

#[async_trait]
impl CleanupExecutor for AzureCleanupExecutor {
    async fn execute(&self, decision: &PolicyDecision, dry_run: bool) -> Result<ActionResult> {
        let start = std::time::Instant::now();

        if dry_run {
            return Ok(ActionResult {
                resource_id: decision.resource_id.clone(),
                action: decision.action.clone(),
                success: true,
                message: "DRY RUN — no action taken".to_string(),
                duration_ms: 0,
                dry_run: true,
            });
        }

        // Re-fetch resource before any destructive action (design decision #10)
        let resource = self.discovery.get_resource(&decision.resource_id).await?;
        if resource.is_none() {
            return Ok(ActionResult {
                resource_id: decision.resource_id.clone(),
                action: decision.action.clone(),
                success: true,
                message: "Resource already gone".to_string(),
                duration_ms: start.elapsed().as_millis() as u64,
                dry_run: false,
            });
        }

        // Check for delete locks before destructive actions
        if matches!(decision.action, CleanupAction::Delete) {
            if self.has_delete_lock(&decision.resource_id).await? {
                return Ok(ActionResult {
                    resource_id: decision.resource_id.clone(),
                    action: decision.action.clone(),
                    success: false,
                    message: "Resource has a CanNotDelete or ReadOnly lock".to_string(),
                    duration_ms: start.elapsed().as_millis() as u64,
                    dry_run: false,
                });
            }
        }

        // Execute the action
        match &decision.action {
            CleanupAction::Delete => self.delete_resource(&decision.resource_id).await?,
            CleanupAction::Deallocate => self.deallocate_vm(&decision.resource_id).await?,
            CleanupAction::Tag(tags) => {
                self.tag_resource(&decision.resource_id, tags).await?
            }
            CleanupAction::Skip => {}
        }

        Ok(ActionResult {
            resource_id: decision.resource_id.clone(),
            action: decision.action.clone(),
            success: true,
            message: "Action completed".to_string(),
            duration_ms: start.elapsed().as_millis() as u64,
            dry_run: false,
        })
    }

    async fn execute_batch(
        &self,
        decisions: &[PolicyDecision],
        dry_run: bool,
    ) -> Result<Vec<ActionResult>> {
        let mut results = Vec::with_capacity(decisions.len());
        for decision in decisions {
            results.push(self.execute(decision, dry_run).await?);
        }
        Ok(results)
    }
}
