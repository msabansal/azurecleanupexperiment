use std::sync::Arc;

use anyhow::{Context, Result};
use clap::Parser;
use tracing::info;

use azure_cleanup_service::audit::logger::AuditLogger;
use azure_cleanup_service::azure::auth::AzureAuthProvider;
use azure_cleanup_service::azure::discovery::AzureResourceGraphDiscovery;
use azure_cleanup_service::azure::executor::AzureCleanupExecutor;
use azure_cleanup_service::config::settings::{AppConfig, CliArgs};
use azure_cleanup_service::engine::policy_engine::PolicyEngine;
use azure_cleanup_service::orchestrator::pipeline::CleanupPipeline;

#[tokio::main]
async fn main() -> Result<()> {
    let args = CliArgs::parse();
    let config = AppConfig::from_cli(args);

    // Initialize tracing
    let filter = config
        .log_level
        .parse::<tracing_subscriber::filter::LevelFilter>()
        .unwrap_or(tracing_subscriber::filter::LevelFilter::INFO);
    tracing_subscriber::fmt().with_max_level(filter).init();

    info!("Azure Cleanup Service starting");
    info!(
        "Mode: {}",
        if config.dry_run { "DRY RUN" } else { "LIVE" }
    );

    // Validate subscriptions
    if config.subscriptions.is_empty() {
        anyhow::bail!("No subscriptions specified. Use --subscriptions to provide one or more subscription IDs.");
    }

    // Initialize policy engine
    let mut policy_engine = PolicyEngine::new().context("Failed to create policy engine")?;
    let policy_count = policy_engine
        .load_policies_from_dir(&config.policy_dir)
        .context("Failed to load policies")?;
    info!("Loaded {} policies from {:?}", policy_count, config.policy_dir);

    // Initialize Azure auth
    let auth = AzureAuthProvider::new().context("Failed to initialize Azure auth")?;
    let token = auth
        .get_token()
        .await
        .context("Failed to acquire Azure token")?;

    // Initialize discovery and executor
    let discovery = Arc::new(AzureResourceGraphDiscovery::new(token.clone()));
    let executor = Arc::new(AzureCleanupExecutor::new(token, discovery.clone()));

    // Initialize audit logger
    let audit = AuditLogger::new(&config.audit_log);

    // Build and run the pipeline
    let mut pipeline = CleanupPipeline::new(
        config,
        policy_engine,
        discovery,
        executor,
        audit,
    );

    let run = pipeline.run().await.context("Cleanup pipeline failed")?;

    // Print summary
    println!("\n=== Cleanup Run Summary ===");
    println!("Run ID:              {}", run.run_id);
    println!("Status:              {:?}", run.status);
    println!("Dry Run:             {}", run.dry_run);
    println!("Resources Discovered: {}", run.resources_discovered);
    println!("Resources Evaluated:  {}", run.resources_evaluated);
    println!("Actions Planned:      {}", run.actions_planned);
    println!("Actions Executed:     {}", run.actions_executed);
    println!(
        "Successes:           {}",
        run.results.iter().filter(|r| r.success).count()
    );
    println!(
        "Failures:            {}",
        run.results.iter().filter(|r| !r.success).count()
    );

    Ok(())
}
