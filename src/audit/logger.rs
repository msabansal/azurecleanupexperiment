use crate::models::{ActionResult, CleanupRun};
use anyhow::{Context, Result};
use std::fs::OpenOptions;
use std::io::Write;
use tracing::info;

pub struct AuditLogger {
    log_path: std::path::PathBuf,
}

impl AuditLogger {
    pub fn new(log_path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            log_path: log_path.into(),
        }
    }

    /// Log a single action result. Returns error if write fails.
    /// CRITICAL: Audit write failure MUST block execution.
    pub fn log_action(&self, result: &ActionResult) -> Result<()> {
        let json = serde_json::to_string(result).context("Failed to serialize action result")?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
            .context("Failed to open audit log")?;
        writeln!(file, "{}", json).context("Failed to write to audit log")?;
        file.flush().context("Failed to flush audit log")?;
        info!("Audit log written for resource: {}", result.resource_id);
        Ok(())
    }

    /// Log a complete cleanup run summary
    pub fn log_run(&self, run: &CleanupRun) -> Result<()> {
        let json = serde_json::to_string(run).context("Failed to serialize cleanup run")?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
            .context("Failed to open audit log")?;
        writeln!(file, "{}", json).context("Failed to write to audit log")?;
        file.flush().context("Failed to flush audit log")?;
        info!("Audit log written for run: {}", run.run_id);
        Ok(())
    }
}