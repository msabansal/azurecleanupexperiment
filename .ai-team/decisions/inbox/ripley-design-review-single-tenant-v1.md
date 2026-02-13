### 2026-02-12: Single-tenant, multi-subscription for v1
**By:** Ripley
**What:** v1 scopes to a single AAD tenant with multiple subscriptions. Multi-tenant support is deferred.
**Why:** Multi-tenant auth significantly complicates credential management and requires cross-tenant consent flows. Single-tenant covers the primary use case (cleaning up orphaned resources within one organization's Azure tenant) without the complexity overhead.
