package cleanup

import future.keywords.in
import future.keywords.contains
import future.keywords.if

# Unattached NSGs (no subnet or NIC associations)
decisions contains decision if {
    input.resource_type == "NetworkSecurityGroup"
    count(input.properties.subnets) == 0
    count(input.properties.networkInterfaces) == 0
    age := resource_age_days(input)
    age > 30
    decision := {
        "action": "Delete",
        "reason": sprintf("Unattached NSG for %d days", [age]),
        "priority": 0,
        "resource_id": input.id,
        "policy_name": "nsgs",
        "params": {},
    }
}
