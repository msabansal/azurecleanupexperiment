use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ResourceType {
    Disk,
    PublicIp,
    NetworkInterface,
    VirtualMachine,
    ResourceGroup,
    NetworkSecurityGroup,
    Snapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,                           // Full ARM resource ID
    pub name: String,
    pub resource_type: ResourceType,
    pub resource_group: String,
    pub subscription_id: String,
    pub location: String,
    pub tags: HashMap<String, String>,
    pub properties: serde_json::Value,        // Raw ARM properties
    pub created_time: Option<DateTime<Utc>>,
    pub changed_time: Option<DateTime<Utc>>,  // Proxy for last_activity in v1
}
