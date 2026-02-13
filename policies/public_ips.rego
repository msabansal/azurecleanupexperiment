package cleanup

import future.keywords.in
import future.keywords.contains
import future.keywords.if

# Unassociated Public IPs (no ipConfiguration)
decisions contains decision if {
    input.resource_type == "PublicIp"
    input.properties.ipConfiguration == null
    age := resource_age_days(input)
    age > 7
    decision := {
        "action": "Delete",
        "reason": sprintf("Unassociated public IP for %d days", [age]),
        "priority": 1,
        "resource_id": input.id,
        "policy_name": "public_ips",
        "params": {},
    }
}
