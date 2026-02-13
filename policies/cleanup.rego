package cleanup

import future.keywords.in
import future.keywords.contains
import future.keywords.if

# Helper: check if resource age exceeds threshold days
resource_age_days(resource) := age if {
    changed_time := time.parse_rfc3339_ns(resource.changed_time)
    now := time.now_ns()
    age := round((now - changed_time) / (24 * 60 * 60 * 1000000000))
}
