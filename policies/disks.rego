package cleanup

import future.keywords.in
import future.keywords.contains
import future.keywords.if

# Unattached disks older than 30 days
decisions contains decision if {
    input.resource_type == "Disk"
    input.properties.diskState == "Unattached"
    age := resource_age_days(input)
    age > 30
    decision := {
        "action": "Delete",
        "reason": sprintf("Unattached disk for %d days", [age]),
        "priority": 1,
        "resource_id": input.id,
        "policy_name": "disks",
        "params": {},
    }
}
