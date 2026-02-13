use clap::Parser;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
#[command(name = "azure-cleanup", about = "Azure orphaned resource cleanup service")]
pub struct CliArgs {
    /// Path to policy directory
    #[arg(long, default_value = "policies")]
    pub policy_dir: PathBuf,

    /// Subscription IDs to scan (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub subscriptions: Vec<String>,

    /// Run in live mode (actually delete resources). Default is dry-run.
    #[arg(long, default_value = "false")]
    pub live: bool,

    /// Maximum resources to discover per run
    #[arg(long, default_value = "50")]
    pub max_resources: usize,

    /// Maximum delete actions per run
    #[arg(long, default_value = "10")]
    pub max_deletes: usize,

    /// Path to audit log file
    #[arg(long, default_value = "audit.jsonl")]
    pub audit_log: PathBuf,

    /// Config file path (optional)
    #[arg(long)]
    pub config: Option<PathBuf>,

    /// Log level
    #[arg(long, default_value = "info")]
    pub log_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub policy_dir: PathBuf,
    pub subscriptions: Vec<String>,
    pub dry_run: bool,
    pub max_resources: usize,
    pub max_deletes: usize,
    pub audit_log: PathBuf,
    pub log_level: String,
}

impl AppConfig {
    pub fn from_cli(args: CliArgs) -> Self {
        Self {
            policy_dir: args.policy_dir,
            subscriptions: args.subscriptions,
            dry_run: !args.live,
            max_resources: args.max_resources,
            max_deletes: args.max_deletes,
            audit_log: args.audit_log,
            log_level: args.log_level,
        }
    }
}