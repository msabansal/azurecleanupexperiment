use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;

use crate::models::resource::{Resource, ResourceType};

/// Trait for discovering Azure resources across subscriptions.
///
/// Contract: Dallas owns this trait; Parker consumes it; Hudson mocks it.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ResourceDiscovery: Send + Sync {
    /// List all resources matching discovery criteria across the given subscriptions.
    async fn list_resources(&self, subscription_ids: &[String]) -> Result<Vec<Resource>>;

    /// Get a single resource by its full ARM resource ID (for re-fetch before delete).
    async fn get_resource(&self, resource_id: &str) -> Result<Option<Resource>>;

    /// List available subscriptions in the current tenant.
    async fn list_subscriptions(&self) -> Result<Vec<String>>;
}

/// Azure Resource Graph based discovery.
///
/// Uses ARG as primary discovery engine (single KQL query across all subscriptions).
pub struct AzureResourceGraphDiscovery {
    client: reqwest::Client,
    token: String,
}

/// Shape returned by the Resource Graph REST API.
#[derive(serde::Deserialize)]
struct ArgResponse {
    data: ArgData,
}

#[derive(serde::Deserialize)]
struct ArgData {
    rows: Vec<Vec<serde_json::Value>>,
}

/// Shape returned by the ARM subscriptions API.
#[derive(serde::Deserialize)]
struct SubscriptionListResponse {
    value: Vec<SubscriptionEntry>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubscriptionEntry {
    subscription_id: String,
}

/// Shape returned by a single ARM resource GET.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArmResource {
    id: String,
    name: String,
    #[serde(rename = "type")]
    resource_type: String,
    location: String,
    tags: Option<HashMap<String, String>>,
    properties: Option<serde_json::Value>,
}

impl AzureResourceGraphDiscovery {
    pub fn new(token: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            token,
        }
    }

    /// Execute an ARG query and parse rows into Resource structs.
    async fn query_resource_graph(
        &self,
        query: &str,
        subscription_ids: &[String],
    ) -> Result<Vec<Resource>> {
        let body = serde_json::json!({
            "query": query,
            "subscriptions": subscription_ids,
        });

        let resp = self
            .client
            .post("https://management.azure.com/providers/Microsoft.ResourceGraph/resources?api-version=2021-03-01")
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await
            .context("ARG query request failed")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("ARG query returned {status}: {text}");
        }

        let arg: ArgResponse = resp.json().await.context("Failed to parse ARG response")?;
        let resources = arg
            .data
            .rows
            .into_iter()
            .filter_map(|row| self.parse_arg_row(&row))
            .collect();
        Ok(resources)
    }

    /// Parse a single ARG row into a Resource.
    ///
    /// Expected columns from the KQL projection:
    ///   0: id, 1: name, 2: type, 3: resourceGroup, 4: subscriptionId,
    ///   5: location, 6: tags, 7: properties, 8: createdTime
    fn parse_arg_row(&self, row: &[serde_json::Value]) -> Option<Resource> {
        let id = row.first()?.as_str()?.to_string();
        let name = row.get(1)?.as_str()?.to_string();
        let rtype = row.get(2)?.as_str()?;
        let rg = row.get(3)?.as_str()?.to_string();
        let sub = row.get(4)?.as_str()?.to_string();
        let location = row.get(5)?.as_str().unwrap_or("unknown").to_string();

        let tags: HashMap<String, String> = row
            .get(6)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();

        let properties = row
            .get(7)
            .cloned()
            .unwrap_or(serde_json::Value::Null);

        let created_time: Option<DateTime<Utc>> = row
            .get(8)
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse().ok());

        let resource_type = parse_resource_type(rtype)?;

        Some(Resource {
            id,
            name,
            resource_type,
            resource_group: rg,
            subscription_id: sub,
            location,
            tags,
            properties,
            created_time,
            changed_time: None,
        })
    }

    /// Discover empty resource groups via ARG.
    pub async fn find_empty_resource_groups(
        &self,
        subscription_ids: &[String],
    ) -> Result<Vec<Resource>> {
        let query = r#"
            ResourceContainers
            | where type == 'microsoft.resources/subscriptions/resourcegroups'
            | where properties.provisioningState == 'Succeeded'
            | join kind=leftouter (
                Resources | summarize count() by resourceGroup, subscriptionId
            ) on $left.name == $right.resourceGroup, $left.subscriptionId == $right.subscriptionId
            | where isnull(count_)
            | project id, name, type, resourceGroup=name, subscriptionId, location, tags, properties
        "#;

        let body = serde_json::json!({
            "query": query,
            "subscriptions": subscription_ids,
        });

        let resp = self
            .client
            .post("https://management.azure.com/providers/Microsoft.ResourceGraph/resources?api-version=2021-03-01")
            .bearer_auth(&self.token)
            .json(&body)
            .send()
            .await
            .context("ARG empty RG query failed")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("ARG empty RG query returned {status}: {text}");
        }

        let arg: ArgResponse = resp.json().await.context("Failed to parse ARG response")?;
        let resources = arg
            .data
            .rows
            .into_iter()
            .filter_map(|row| self.parse_arg_row(&row))
            .collect();
        Ok(resources)
    }
}

/// Map an Azure resource type string to our ResourceType enum.
/// Returns None for types we don't track in v1.
fn parse_resource_type(azure_type: &str) -> Option<ResourceType> {
    match azure_type.to_lowercase().as_str() {
        "microsoft.compute/virtualmachines" => Some(ResourceType::VirtualMachine),
        "microsoft.compute/disks" => Some(ResourceType::Disk),
        "microsoft.network/networkinterfaces" => Some(ResourceType::NetworkInterface),
        "microsoft.network/publicipaddresses" => Some(ResourceType::PublicIp),
        "microsoft.network/networksecuritygroups" => Some(ResourceType::NetworkSecurityGroup),
        "microsoft.compute/snapshots" => Some(ResourceType::Snapshot),
        "microsoft.resources/subscriptions/resourcegroups" => Some(ResourceType::ResourceGroup),
        _ => None,
    }
}

#[async_trait]
impl ResourceDiscovery for AzureResourceGraphDiscovery {
    async fn list_resources(&self, subscription_ids: &[String]) -> Result<Vec<Resource>> {
        let query = r#"
            Resources
            | where type in~ (
                'microsoft.compute/disks',
                'microsoft.network/publicipaddresses',
                'microsoft.network/networkinterfaces',
                'microsoft.compute/virtualmachines',
                'microsoft.network/networksecuritygroups',
                'microsoft.compute/snapshots'
            )
            | project id, name, type, resourceGroup, subscriptionId, location, tags, properties,
                      createdTime=todatetime(properties.timeCreated)
        "#;
        self.query_resource_graph(query, subscription_ids).await
    }

    async fn get_resource(&self, resource_id: &str) -> Result<Option<Resource>> {
        let url = format!(
            "https://management.azure.com{resource_id}?api-version=2023-07-01"
        );

        let resp = self
            .client
            .get(&url)
            .bearer_auth(&self.token)
            .send()
            .await
            .context("ARM get_resource request failed")?;

        if resp.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("ARM get_resource returned {status}: {text}");
        }

        let arm: ArmResource = resp.json().await.context("Failed to parse ARM resource")?;

        let segments: Vec<&str> = arm.id.split('/').collect();
        let rg = segments
            .windows(2)
            .find(|w| w[0].eq_ignore_ascii_case("resourceGroups"))
            .map(|w| w[1].to_string())
            .unwrap_or_default();

        let sub = segments
            .windows(2)
            .find(|w| w[0].eq_ignore_ascii_case("subscriptions"))
            .map(|w| w[1].to_string())
            .unwrap_or_default();

        let resource_type = match parse_resource_type(&arm.resource_type) {
            Some(rt) => rt,
            None => return Ok(None), // Type not in our v1 scope
        };

        Ok(Some(Resource {
            id: arm.id,
            name: arm.name,
            resource_type,
            resource_group: rg,
            subscription_id: sub,
            location: arm.location,
            tags: arm.tags.unwrap_or_default(),
            properties: arm.properties.unwrap_or(serde_json::Value::Null),
            created_time: None,
            changed_time: None,
        }))
    }

    async fn list_subscriptions(&self) -> Result<Vec<String>> {
        let resp = self
            .client
            .get("https://management.azure.com/subscriptions?api-version=2022-12-01")
            .bearer_auth(&self.token)
            .send()
            .await
            .context("ARM list_subscriptions request failed")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            anyhow::bail!("ARM list_subscriptions returned {status}: {text}");
        }

        let list: SubscriptionListResponse = resp
            .json()
            .await
            .context("Failed to parse subscriptions response")?;
        Ok(list.value.into_iter().map(|s| s.subscription_id).collect())
    }
}
