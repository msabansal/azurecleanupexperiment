package cleanup

import future.keywords.in
import future.keywords.contains
import future.keywords.if

# Empty resource groups
decisions contains decision if {
    input.resource_type == "ResourceGroup"
    input.properties.resourceCount == 0
    age := resource_age_days(input)
    age > 7
    decision := {
        "action": "Delete",
        "reason": sprintf("Empty resource group for %d days", [age]),
        "priority": 0,
        "resource_id": input.id,
        "policy_name": "resource_groups",
        "params": {},
    }
}
