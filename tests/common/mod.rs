use azure_cleanup_service::models::*;
use std::collections::HashMap;
use chrono::Utc;

pub fn sample_unattached_disk() -> Resource {
    Resource {
        id: "/subscriptions/00000000-0000-0000-0000-000000000001/resourceGroups/test-rg/providers/Microsoft.Compute/disks/orphaned-disk-01".to_string(),
        name: "orphaned-disk-01".to_string(),
        resource_type: ResourceType::Disk,
        resource_group: "test-rg".to_string(),
        subscription_id: "00000000-0000-0000-0000-000000000001".to_string(),
        location: "eastus".to_string(),
        tags: HashMap::new(),
        properties: serde_json::json!({
            "diskState": "Unattached",
            "diskSizeGB": 128,
            "timeCreated": "2024-01-01T00:00:00Z"
        }),
        created_time: Some(Utc::now() - chrono::Duration::days(90)),
        changed_time: Some(Utc::now() - chrono::Duration::days(60)),
    }
}

pub fn sample_attached_disk() -> Resource {
    let mut disk = sample_unattached_disk();
    disk.name = "attached-disk-01".to_string();
    disk.properties = serde_json::json!({
        "diskState": "Attached",
        "diskSizeGB": 256,
        "managedBy": "/subscriptions/.../virtualMachines/my-vm"
    });
    disk
}

pub fn sample_unassociated_pip() -> Resource {
    Resource {
        id: "/subscriptions/00000000-0000-0000-0000-000000000001/resourceGroups/test-rg/providers/Microsoft.Network/publicIPAddresses/orphaned-pip-01".to_string(),
        name: "orphaned-pip-01".to_string(),
        resource_type: ResourceType::PublicIp,
        resource_group: "test-rg".to_string(),
        subscription_id: "00000000-0000-0000-0000-000000000001".to_string(),
        location: "eastus".to_string(),
        tags: HashMap::new(),
        properties: serde_json::json!({
            "ipConfiguration": null,
            "ipAddress": "20.0.0.1"
        }),
        created_time: Some(Utc::now() - chrono::Duration::days(45)),
        changed_time: Some(Utc::now() - chrono::Duration::days(45)),
    }
}

pub fn sample_unassociated_nic() -> Resource {
    Resource {
        id: "/subscriptions/00000000-0000-0000-0000-000000000001/resourceGroups/test-rg/providers/Microsoft.Network/networkInterfaces/orphaned-nic-01".to_string(),
        name: "orphaned-nic-01".to_string(),
        resource_type: ResourceType::NetworkInterface,
        resource_group: "test-rg".to_string(),
        subscription_id: "00000000-0000-0000-0000-000000000001".to_string(),
        location: "eastus".to_string(),
        tags: HashMap::new(),
        properties: serde_json::json!({
            "virtualMachine": null,
            "ipConfigurations": []
        }),
        created_time: Some(Utc::now() - chrono::Duration::days(30)),
        changed_time: Some(Utc::now() - chrono::Duration::days(30)),
    }
}

pub fn sample_stopped_vm() -> Resource {
    Resource {
        id: "/subscriptions/00000000-0000-0000-0000-000000000001/resourceGroups/test-rg/providers/Microsoft.Compute/virtualMachines/stopped-vm-01".to_string(),
        name: "stopped-vm-01".to_string(),
        resource_type: ResourceType::VirtualMachine,
        resource_group: "test-rg".to_string(),
        subscription_id: "00000000-0000-0000-0000-000000000001".to_string(),
        location: "eastus".to_string(),
        tags: HashMap::new(),
        properties: serde_json::json!({
            "powerState": "deallocated",
            "vmId": "vm-guid-001"
        }),
        created_time: Some(Utc::now() - chrono::Duration::days(60)),
        changed_time: Some(Utc::now() - chrono::Duration::days(45)),
    }
}

pub fn sample_old_snapshot() -> Resource {
    Resource {
        id: "/subscriptions/00000000-0000-0000-0000-000000000001/resourceGroups/test-rg/providers/Microsoft.Compute/snapshots/old-snapshot-01".to_string(),
        name: "old-snapshot-01".to_string(),
        resource_type: ResourceType::Snapshot,
        resource_group: "test-rg".to_string(),
        subscription_id: "00000000-0000-0000-0000-000000000001".to_string(),
        location: "eastus".to_string(),
        tags: HashMap::new(),
        properties: serde_json::json!({
            "timeCreated": "2024-01-15T00:00:00Z",
            "diskSizeGB": 64
        }),
        created_time: Some(Utc::now() - chrono::Duration::days(120)),
        changed_time: Some(Utc::now() - chrono::Duration::days(120)),
    }
}