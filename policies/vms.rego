package cleanup

import future.keywords.in
import future.keywords.contains
import future.keywords.if

# Stopped/deallocated VMs older than 30 days
decisions contains decision if {
    input.resource_type == "VirtualMachine"
    input.properties.powerState == "PowerState/deallocated"
    age := resource_age_days(input)
    age > 30
    decision := {
        "action": "Delete",
        "reason": sprintf("Deallocated VM for %d days", [age]),
        "priority": 1,
        "resource_id": input.id,
        "policy_name": "vms",
        "params": {},
    }
}

# Stopped/deallocated VMs between 14 and 30 days — tag for review
decisions contains decision if {
    input.resource_type == "VirtualMachine"
    input.properties.powerState == "PowerState/deallocated"
    age := resource_age_days(input)
    age > 14
    age <= 30
    decision := {
        "action": "Tag",
        "reason": sprintf("Deallocated VM for %d days — flagged for review", [age]),
        "priority": 0,
        "resource_id": input.id,
        "policy_name": "vms",
        "params": {"tags": {"cleanup-candidate": "true"}},
    }
}
