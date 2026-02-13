mod common;

use azure_cleanup_service::engine::policy_engine::PolicyEngine;
use azure_cleanup_service::models::CleanupAction;
use std::path::Path;

fn policy_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("policies")
}

#[test]
fn test_load_policies_from_directory() {
    let mut engine = PolicyEngine::new().unwrap();
    let count = engine.load_policies_from_dir(&policy_dir()).unwrap();
    assert!(count >= 1, "Should load at least one .rego policy file");
}

#[test]
fn test_unattached_disk_gets_delete_decision() {
    let mut engine = PolicyEngine::new().unwrap();
    engine.load_policies_from_dir(&policy_dir()).unwrap();

    let disk = common::sample_unattached_disk();
    let decisions = engine.evaluate(&disk);

    assert!(
        !decisions.is_empty(),
        "Unattached disk should get at least one decision"
    );
    assert!(
        decisions
            .iter()
            .any(|d| matches!(d.action, CleanupAction::Delete)),
        "Unattached disk should get a Delete decision"
    );
}

#[test]
fn test_attached_disk_gets_no_decisions() {
    let mut engine = PolicyEngine::new().unwrap();
    engine.load_policies_from_dir(&policy_dir()).unwrap();

    let disk = common::sample_attached_disk();
    let decisions = engine.evaluate(&disk);

    assert!(
        decisions.is_empty(),
        "Attached disk should get no decisions (default-deny)"
    );
}

#[test]
fn test_policy_evaluation_error_returns_empty_decisions() {
    // Engine with no policies loaded — evaluating should return empty (default-deny)
    let mut engine = PolicyEngine::new().unwrap();

    let disk = common::sample_unattached_disk();
    let decisions = engine.evaluate(&disk);

    assert!(
        decisions.is_empty(),
        "Policy evaluation without loaded policies should return empty decisions (default-deny)"
    );
}
