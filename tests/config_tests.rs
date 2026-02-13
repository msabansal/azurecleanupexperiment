mod common;

use azure_cleanup_service::config::{AppConfig, CliArgs};
use clap::Parser;

#[test]
fn test_default_config_is_dry_run() {
    let args = CliArgs::try_parse_from(["azure-cleanup"]).unwrap();
    let config = AppConfig::from_cli(args);
    assert!(config.dry_run, "Default config must be dry-run");
}

#[test]
fn test_default_max_resources() {
    let args = CliArgs::try_parse_from(["azure-cleanup"]).unwrap();
    let config = AppConfig::from_cli(args);
    assert_eq!(config.max_resources, 50);
}

#[test]
fn test_default_max_deletes() {
    let args = CliArgs::try_parse_from(["azure-cleanup"]).unwrap();
    let config = AppConfig::from_cli(args);
    assert_eq!(config.max_deletes, 10);
}

#[test]
fn test_live_flag_disables_dry_run() {
    let args = CliArgs::try_parse_from(["azure-cleanup", "--live"]).unwrap();
    let config = AppConfig::from_cli(args);
    assert!(!config.dry_run, "--live flag should disable dry_run");
}

#[test]
fn test_subscriptions_parsing() {
    let args = CliArgs::try_parse_from([
        "azure-cleanup",
        "--subscriptions",
        "sub-1,sub-2,sub-3",
    ])
    .unwrap();
    let config = AppConfig::from_cli(args);
    assert_eq!(config.subscriptions, vec!["sub-1", "sub-2", "sub-3"]);
}

#[test]
fn test_custom_max_resources() {
    let args = CliArgs::try_parse_from([
        "azure-cleanup",
        "--max-resources",
        "100",
    ])
    .unwrap();
    let config = AppConfig::from_cli(args);
    assert_eq!(config.max_resources, 100);
}

#[test]
fn test_custom_max_deletes() {
    let args = CliArgs::try_parse_from([
        "azure-cleanup",
        "--max-deletes",
        "25",
    ])
    .unwrap();
    let config = AppConfig::from_cli(args);
    assert_eq!(config.max_deletes, 25);
}

#[test]
fn test_default_audit_log_path() {
    let args = CliArgs::try_parse_from(["azure-cleanup"]).unwrap();
    let config = AppConfig::from_cli(args);
    assert_eq!(config.audit_log.to_str().unwrap(), "audit.jsonl");
}

#[test]
fn test_default_log_level() {
    let args = CliArgs::try_parse_from(["azure-cleanup"]).unwrap();
    let config = AppConfig::from_cli(args);
    assert_eq!(config.log_level, "info");
}

#[test]
fn test_custom_policy_dir() {
    let args = CliArgs::try_parse_from([
        "azure-cleanup",
        "--policy-dir",
        "/custom/policies",
    ])
    .unwrap();
    let config = AppConfig::from_cli(args);
    assert_eq!(config.policy_dir.to_str().unwrap(), "/custom/policies");
}
