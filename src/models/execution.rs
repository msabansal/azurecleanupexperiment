use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RunStatus {
    DryRun,
    Completed,
    PartialFailure,
    Failed,
    Aborted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub resource_id: String,
    pub action: super::policy::CleanupAction,
    pub success: bool,
    pub message: String,
    pub duration_ms: u64,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupRun {
    pub run_id: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub status: RunStatus,
    pub resources_discovered: usize,
    pub resources_evaluated: usize,
    pub actions_planned: usize,
    pub actions_executed: usize,
    pub results: Vec<ActionResult>,
    pub dry_run: bool,
}
