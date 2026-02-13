use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CleanupAction {
    Delete,
    Deallocate,
    Tag(HashMap<String, String>),
    Skip,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionPriority {
    Low = 0,
    Medium = 1,
    High = 2,
    Critical = 3,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDecision {
    pub resource_id: String,
    pub action: CleanupAction,
    pub reason: String,
    pub priority: ActionPriority,
    pub policy_name: String,
    pub params: HashMap<String, serde_json::Value>,
}
