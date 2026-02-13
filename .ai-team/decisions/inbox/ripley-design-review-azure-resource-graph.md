### 2026-02-12: Azure Resource Graph as primary discovery engine
**By:** Ripley
**What:** Use Azure Resource Graph (ARG) for cross-subscription resource discovery, with ARM enumeration as fallback.
**Why:** ARG supports KQL queries across all subscriptions in a single call, returning results in seconds vs minutes for per-subscription ARM enumeration. This is critical for tenants with many subscriptions and large resource counts. ARM fallback handles resource types ARG doesn't index well.
