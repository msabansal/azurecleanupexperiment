package cleanup

import future.keywords.in
import future.keywords.contains
import future.keywords.if

# Unassociated NICs (no virtualMachine attached)
decisions contains decision if {
    input.resource_type == "NetworkInterface"
    input.properties.virtualMachine == null
    age := resource_age_days(input)
    age > 14
    decision := {
        "action": "Delete",
        "reason": sprintf("Unassociated NIC for %d days", [age]),
        "priority": 0,
        "resource_id": input.id,
        "policy_name": "nics",
        "params": {},
    }
}
