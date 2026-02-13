use regorus::Engine;
use crate::models::{Resource, PolicyDecision, CleanupAction, ActionPriority};
use anyhow::{Result, Context};
use std::path::Path;
use std::collections::HashMap;
use tracing::{warn, info, error};

pub struct PolicyEngine {
    engine: Engine,
}

impl PolicyEngine {
    /// Create a new PolicyEngine
    pub fn new() -> Result<Self> {
        let engine = Engine::new();
        Ok(Self { engine })
    }

    /// Load a Rego policy file
    pub fn load_policy(&mut self, path: &Path) -> Result<()> {
        self.engine
            .add_policy_from_file(path)
            .with_context(|| format!("Failed to load policy from {}", path.display()))?;
        info!("Loaded policy from {}", path.display());
        Ok(())
    }

    /// Load all .rego files from a directory
    pub fn load_policies_from_dir(&mut self, dir: &Path) -> Result<usize> {
        let mut count = 0;
        let entries = std::fs::read_dir(dir)
            .with_context(|| format!("Failed to read policy directory {}", dir.display()))?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "rego") {
                self.load_policy(&path)?;
                count += 1;
            }
        }
        info!("Loaded {} policies from {}", count, dir.display());
        Ok(count)
    }

    /// Evaluate a single resource against all loaded policies.
    /// Returns decisions. On ANY error, returns empty vec (default-deny).
    pub fn evaluate(&mut self, resource: &Resource) -> Vec<PolicyDecision> {
        match self.evaluate_inner(resource) {
            Ok(decisions) => decisions,
            Err(e) => {
                error!(
                    resource_id = %resource.id,
                    error = %e,
                    "Policy evaluation failed — default-deny, skipping resource"
                );
                Vec::new()
            }
        }
    }

    fn evaluate_inner(&mut self, resource: &Resource) -> Result<Vec<PolicyDecision>> {
        let input_json = serde_json::to_string(resource)
            .context("Failed to serialize resource to JSON")?;
        self.engine
            .set_input_json(&input_json)
            .context("Failed to set input on Regorus engine")?;

        let result = self.engine
            .eval_rule("data.cleanup.decisions".to_string())
            .context("Failed to evaluate data.cleanup.decisions")?;

        let json_value = regorus_to_json(&result);
        self.parse_decisions(&json_value, &resource.id)
    }

    fn parse_decisions(
        &self,
        value: &serde_json::Value,
        resource_id: &str,
    ) -> Result<Vec<PolicyDecision>> {
        let arr = match value.as_array() {
            Some(a) => a,
            None => {
                warn!(resource_id, "decisions did not evaluate to an array");
                return Ok(Vec::new());
            }
        };

        let mut decisions = Vec::new();
        for item in arr {
            match parse_single_decision(item) {
                Some(d) => decisions.push(d),
                None => {
                    warn!(resource_id, decision = %item, "Failed to parse decision object");
                }
            }
        }
        Ok(decisions)
    }

    /// Evaluate multiple resources, returning a map of resource_id -> decisions
    pub fn evaluate_batch(
        &mut self,
        resources: &[Resource],
    ) -> HashMap<String, Vec<PolicyDecision>> {
        let mut results = HashMap::new();
        for resource in resources {
            let decisions = self.evaluate(resource);
            if !decisions.is_empty() {
                results.insert(resource.id.clone(), decisions);
            }
        }
        results
    }

    /// Resolve conflicts: highest priority wins; at same priority, most conservative action wins.
    /// Conservatism order: Skip > Tag > Deallocate > Delete
    pub fn resolve_conflicts(decisions: Vec<PolicyDecision>) -> Vec<PolicyDecision> {
        let mut by_resource: HashMap<String, Vec<PolicyDecision>> = HashMap::new();
        for d in decisions {
            by_resource.entry(d.resource_id.clone()).or_default().push(d);
        }

        let mut resolved = Vec::new();
        for (_rid, mut decs) in by_resource {
            if decs.len() == 1 {
                resolved.push(decs.remove(0));
            } else {
                // Sort: highest priority first, then most conservative action first
                decs.sort_by(|a, b| {
                    b.priority
                        .cmp(&a.priority)
                        .then_with(|| action_conservatism(&b.action).cmp(&action_conservatism(&a.action)))
                });
                resolved.push(decs.remove(0));
            }
        }
        resolved
    }
}

/// Conservatism score: higher = safer / more conservative
fn action_conservatism(action: &CleanupAction) -> u8 {
    match action {
        CleanupAction::Skip => 4,
        CleanupAction::Tag(_) => 3,
        CleanupAction::Deallocate => 2,
        CleanupAction::Delete => 1,
    }
}

/// Parse a single Rego decision JSON object into a PolicyDecision
fn parse_single_decision(value: &serde_json::Value) -> Option<PolicyDecision> {
    let obj = value.as_object()?;
    let resource_id = obj.get("resource_id")?.as_str()?.to_string();
    let action_str = obj.get("action")?.as_str()?;
    let reason = obj.get("reason")?.as_str()?.to_string();
    let priority_num = obj.get("priority")?.as_u64()?;
    let policy_name = obj
        .get("policy_name")
        .and_then(|v| v.as_str())
        .unwrap_or("cleanup")
        .to_string();

    let action = match action_str {
        "Delete" => CleanupAction::Delete,
        "Deallocate" => CleanupAction::Deallocate,
        "Skip" => CleanupAction::Skip,
        "Tag" => {
            let tags = obj
                .get("params")
                .and_then(|p| p.get("tags"))
                .and_then(|t| serde_json::from_value::<HashMap<String, String>>(t.clone()).ok())
                .unwrap_or_default();
            CleanupAction::Tag(tags)
        }
        _ => return None,
    };

    let priority = match priority_num {
        0 => ActionPriority::Low,
        1 => ActionPriority::Medium,
        2 => ActionPriority::High,
        3 => ActionPriority::Critical,
        _ => ActionPriority::Low,
    };

    let params: HashMap<String, serde_json::Value> = obj
        .get("params")
        .and_then(|p| serde_json::from_value(p.clone()).ok())
        .unwrap_or_default();

    Some(PolicyDecision {
        resource_id,
        action,
        reason,
        priority,
        policy_name,
        params,
    })
}

/// Convert a regorus::Value to serde_json::Value
fn regorus_to_json(value: &regorus::Value) -> serde_json::Value {
    match value {
        regorus::Value::Null => serde_json::Value::Null,
        regorus::Value::Undefined => serde_json::Value::Null,
        regorus::Value::Bool(b) => serde_json::Value::Bool(*b),
        regorus::Value::String(s) => serde_json::Value::String(s.to_string()),
        regorus::Value::Number(n) => {
            let raw = format!("{n:?}");
            // Strip "Number(" prefix and ")" suffix if Debug wraps it
            let s = raw
                .strip_prefix("Number(")
                .and_then(|s| s.strip_suffix(')'))
                .unwrap_or(&raw);
            if let Ok(i) = s.parse::<i64>() {
                serde_json::json!(i)
            } else if let Ok(f) = s.parse::<f64>() {
                serde_json::Number::from_f64(f)
                    .map(serde_json::Value::Number)
                    .unwrap_or(serde_json::Value::Null)
            } else {
                serde_json::Value::Null
            }
        }
        regorus::Value::Array(arr) => {
            serde_json::Value::Array(arr.iter().map(regorus_to_json).collect())
        }
        regorus::Value::Set(set) => {
            serde_json::Value::Array(set.iter().map(regorus_to_json).collect())
        }
        regorus::Value::Object(obj) => {
            let map: serde_json::Map<String, serde_json::Value> = obj
                .iter()
                .map(|(k, v)| {
                    let key = match k {
                        regorus::Value::String(s) => s.to_string(),
                        other => format!("{other}"),
                    };
                    (key, regorus_to_json(v))
                })
                .collect();
            serde_json::Value::Object(map)
        }
    }
}
