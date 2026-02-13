use std::sync::Arc;

use anyhow::{Context, Result};
use chrono::Utc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::audit::logger::AuditLogger;
use crate::azure::discovery::ResourceDiscovery;
use crate::azure::executor::CleanupExecutor;
use crate::config::settings::AppConfig;
use crate::engine::policy_engine::PolicyEngine;
use crate::models::execution::{CleanupRun, RunStatus};
use crate::models::policy::CleanupAction;

/// Orchestrator pipeline: Discover → Evaluate → Safety Limits → Execute → Audit
pub struct CleanupPipeline {
    config: AppConfig,
    policy_engine: PolicyEngine,
    discovery: Arc<dyn ResourceDiscovery>,
    executor: Arc<dyn CleanupExecutor>,
    audit: AuditLogger,
}

impl CleanupPipeline {
    pub fn new(
        config: AppConfig,
        policy_engine: PolicyEngine,
        discovery: Arc<dyn ResourceDiscovery>,
        executor: Arc<dyn CleanupExecutor>,
        audit: AuditLogger,
    ) -> Self {
        Self {
            config,
            policy_engine,
            discovery,
            executor,
            audit,
        }
    }

    /// Run the full cleanup pipeline.
    pub async fn run(&mut self) -> Result<CleanupRun> {
        let run_id = Uuid::new_v4().to_string();
        let started_at = Utc::now();

        info!(
            run_id = %run_id,
            dry_run = self.config.dry_run,
            subscriptions = ?self.config.subscriptions,
            "Starting cleanup run"
        );

        // Phase 1: Discover
        info!("Phase 1: Discovering resources...");
        let mut resources = self
            .discovery
            .list_resources(&self.config.subscriptions)
            .await
            .context("Resource discovery failed")?;

        info!("Discovered {} resources", resources.len());

        // Apply max_resources safety limit
        if resources.len() > self.config.max_resources {
            warn!(
                "Discovered {} resources exceeds max_resources limit of {}. Truncating.",
                resources.len(),
                self.config.max_resources
            );
            resources.truncate(self.config.max_resources);
        }

        let resources_discovered = resources.len();

        // Phase 2: Evaluate policies
        info!("Phase 2: Evaluating policies against {} resources...", resources.len());
        let decision_map = self.policy_engine.evaluate_batch(&resources);

        let resources_evaluated = resources.len();
        let all_decisions: Vec<_> = decision_map.into_values().flatten().collect();

        info!("Policy evaluation produced {} decisions", all_decisions.len());

        // Phase 3: Resolve conflicts
        let mut resolved = PolicyEngine::resolve_conflicts(all_decisions);
        info!("After conflict resolution: {} actions", resolved.len());

        // Apply max_deletes safety limit
        let delete_count = resolved
            .iter()
            .filter(|d| matches!(d.action, CleanupAction::Delete))
            .count();

        if delete_count > self.config.max_deletes {
            warn!(
                "Delete count {} exceeds max_deletes limit of {}. Removing excess deletes.",
                delete_count,
                self.config.max_deletes
            );
            let mut seen_deletes = 0;
            resolved.retain(|d| {
                if matches!(d.action, CleanupAction::Delete) {
                    seen_deletes += 1;
                    seen_deletes <= self.config.max_deletes
                } else {
                    true
                }
            });
        }

        let actions_planned = resolved.len();

        // Phase 4: Execute
        info!(
            "Phase 4: Executing {} actions (dry_run={})...",
            resolved.len(),
            self.config.dry_run
        );

        let mut results = Vec::new();
        let mut actions_executed = 0;

        for decision in &resolved {
            match self.executor.execute(decision, self.config.dry_run).await {
                Ok(result) => {
                    // Audit each action — failure blocks further execution
                    if let Err(e) = self.audit.log_action(&result) {
                        error!(
                            "AUDIT WRITE FAILURE for resource {}. Aborting run: {}",
                            result.resource_id, e
                        );
                        results.push(result);
                        return Ok(CleanupRun {
                            run_id,
                            started_at,
                            completed_at: Some(Utc::now()),
                            status: RunStatus::Aborted,
                            resources_discovered,
                            resources_evaluated,
                            actions_planned,
                            actions_executed,
                            results,
                            dry_run: self.config.dry_run,
                        });
                    }
                    actions_executed += 1;
                    results.push(result);
                }
                Err(e) => {
                    error!(
                        "Execution failed for resource {}: {}",
                        decision.resource_id, e
                    );
                    let err_result = crate::models::execution::ActionResult {
                        resource_id: decision.resource_id.clone(),
                        action: decision.action.clone(),
                        success: false,
                        message: format!("Execution error: {e}"),
                        duration_ms: 0,
                        dry_run: self.config.dry_run,
                    };
                    if let Err(ae) = self.audit.log_action(&err_result) {
                        error!("AUDIT WRITE FAILURE: {}. Aborting run.", ae);
                        results.push(err_result);
                        return Ok(CleanupRun {
                            run_id,
                            started_at,
                            completed_at: Some(Utc::now()),
                            status: RunStatus::Aborted,
                            resources_discovered,
                            resources_evaluated,
                            actions_planned,
                            actions_executed,
                            results,
                            dry_run: self.config.dry_run,
                        });
                    }
                    results.push(err_result);
                }
            }
        }

        // Determine final status
        let any_failures = results.iter().any(|r| !r.success);
        let all_failures = results.iter().all(|r| !r.success);
        let status = if self.config.dry_run {
            RunStatus::DryRun
        } else if all_failures && !results.is_empty() {
            RunStatus::Failed
        } else if any_failures {
            RunStatus::PartialFailure
        } else {
            RunStatus::Completed
        };

        let run = CleanupRun {
            run_id,
            started_at,
            completed_at: Some(Utc::now()),
            status,
            resources_discovered,
            resources_evaluated,
            actions_planned,
            actions_executed,
            results,
            dry_run: self.config.dry_run,
        };

        // Log the run summary
        self.audit
            .log_run(&run)
            .context("Failed to write run summary to audit log")?;

        info!(
            "Cleanup run complete: {} discovered, {} evaluated, {} planned, {} executed",
            run.resources_discovered,
            run.resources_evaluated,
            run.actions_planned,
            run.actions_executed
        );

        Ok(run)
    }
}