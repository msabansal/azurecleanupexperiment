package cleanup

import future.keywords.in
import future.keywords.contains
import future.keywords.if

# Old snapshots beyond retention threshold (90 days)
decisions contains decision if {
    input.resource_type == "Snapshot"
    age := resource_age_days(input)
    age > 90
    decision := {
        "action": "Delete",
        "reason": sprintf("Snapshot older than 90 days (%d days)", [age]),
        "priority": 0,
        "resource_id": input.id,
        "policy_name": "snapshots",
        "params": {},
    }
}
