mod common;

use azure_cleanup_service::audit::AuditLogger;
use azure_cleanup_service::models::{ActionResult, CleanupAction, CleanupRun, RunStatus};
use chrono::Utc;
use std::fs;
use std::io::{BufRead, BufReader};

fn temp_audit_path(test_name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("audit_test_{}.jsonl", test_name))
}

fn cleanup(path: &std::path::Path) {
    let _ = fs::remove_file(path);
}

fn sample_action_result() -> ActionResult {
    ActionResult {
        resource_id: "/subscriptions/00000000/resourceGroups/test-rg/providers/Microsoft.Compute/disks/disk-01".to_string(),
        action: CleanupAction::Delete,
        success: true,
        message: "Deleted successfully".to_string(),
        duration_ms: 1234,
        dry_run: false,
    }
}

fn sample_cleanup_run() -> CleanupRun {
    CleanupRun {
        run_id: "test-run-001".to_string(),
        started_at: Utc::now(),
        completed_at: Some(Utc::now()),
        status: RunStatus::Completed,
        resources_discovered: 10,
        resources_evaluated: 8,
        actions_planned: 3,
        actions_executed: 3,
        results: vec![sample_action_result()],
        dry_run: false,
    }
}

#[test]
fn test_log_action_writes_valid_json() {
    let path = temp_audit_path("valid_json");
    cleanup(&path);

    let logger = AuditLogger::new(&path);
    let result = sample_action_result();
    logger.log_action(&result).unwrap();

    let content = fs::read_to_string(&path).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(content.trim()).unwrap();
    assert_eq!(parsed["success"], true);
    assert!(parsed["resource_id"].as_str().unwrap().contains("disk-01"));

    cleanup(&path);
}

#[test]
fn test_log_action_appends_to_file() {
    let path = temp_audit_path("append");
    cleanup(&path);

    let logger = AuditLogger::new(&path);

    let mut r1 = sample_action_result();
    r1.resource_id = "resource-1".to_string();
    logger.log_action(&r1).unwrap();

    let mut r2 = sample_action_result();
    r2.resource_id = "resource-2".to_string();
    logger.log_action(&r2).unwrap();

    let file = fs::File::open(&path).unwrap();
    let reader = BufReader::new(file);
    let lines: Vec<String> = reader.lines().map(|l| l.unwrap()).collect();

    assert_eq!(lines.len(), 2, "Should have two JSON lines");

    let parsed1: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
    let parsed2: serde_json::Value = serde_json::from_str(&lines[1]).unwrap();
    assert_eq!(parsed1["resource_id"], "resource-1");
    assert_eq!(parsed2["resource_id"], "resource-2");

    cleanup(&path);
}

#[test]
fn test_log_run_writes_complete_record() {
    let path = temp_audit_path("run_record");
    cleanup(&path);

    let logger = AuditLogger::new(&path);
    let run = sample_cleanup_run();
    logger.log_run(&run).unwrap();

    let content = fs::read_to_string(&path).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(content.trim()).unwrap();

    assert_eq!(parsed["run_id"], "test-run-001");
    assert_eq!(parsed["status"], "Completed");
    assert_eq!(parsed["resources_discovered"], 10);
    assert_eq!(parsed["actions_executed"], 3);
    assert!(parsed["results"].is_array());
    assert_eq!(parsed["results"].as_array().unwrap().len(), 1);

    cleanup(&path);
}

#[test]
fn test_read_back_and_deserialize_action_result() {
    let path = temp_audit_path("deserialize_action");
    cleanup(&path);

    let logger = AuditLogger::new(&path);
    let original = sample_action_result();
    logger.log_action(&original).unwrap();

    let content = fs::read_to_string(&path).unwrap();
    let deserialized: ActionResult = serde_json::from_str(content.trim()).unwrap();

    assert_eq!(deserialized.resource_id, original.resource_id);
    assert_eq!(deserialized.success, original.success);
    assert_eq!(deserialized.message, original.message);
    assert_eq!(deserialized.dry_run, original.dry_run);

    cleanup(&path);
}

#[test]
fn test_read_back_and_deserialize_cleanup_run() {
    let path = temp_audit_path("deserialize_run");
    cleanup(&path);

    let logger = AuditLogger::new(&path);
    let original = sample_cleanup_run();
    logger.log_run(&original).unwrap();

    let content = fs::read_to_string(&path).unwrap();
    let deserialized: CleanupRun = serde_json::from_str(content.trim()).unwrap();

    assert_eq!(deserialized.run_id, original.run_id);
    assert_eq!(deserialized.resources_discovered, original.resources_discovered);
    assert_eq!(deserialized.results.len(), 1);

    cleanup(&path);
}
