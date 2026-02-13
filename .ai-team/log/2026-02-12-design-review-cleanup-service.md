# Design Review — 2026-02-12
**Facilitator:** Ripley
**Participants:** Parker, Dallas, Hudson
**Context:** Build Azure cleanup service with Regorus rule engine

## Decisions

1. **Language: Rust** — Parker advocated Python (faster velocity, better Azure SDK), Dallas advocated Rust (native Regorus, Azure gaps solvable with REST), Hudson assumed Rust (type safety for destructive ops). **Ruling: Rust.** This service deletes cloud resources — type safety and compile-time guarantees outweigh velocity gains. Regorus is Rust-native (zero FFI), and the Python bindings are fragmented (Parker flagged `lakera-regorus` vs `hobofan-regorus` namespace issues). Dallas will use ARM REST fallbacks where the Rust Azure SDK has gaps.

2. **Azure Resource Graph as primary discovery engine** — Dallas proposed ARG over per-subscription ARM enumeration. Single KQL query across all subscriptions, returns in seconds vs minutes. ARM enumeration as fallback. Approved.

3. **Single-tenant, multi-subscription for v1** — Multi-tenant significantly complicates auth. We scope v1 to one AAD tenant with multiple subscriptions. Approved.

4. **Default-deny on policy errors** — Hudson flagged that Regorus errors or empty results must NEVER default to "allow cleanup." If policy evaluation fails for any reason, the resource is skipped. This is a hard architectural constraint. Approved.

5. **Dry-run by default** — All three agents agreed. Production deletes require explicit `--live` flag. `dry_run=true` is the default for every run.

6. **Rego policy contract** — All policies use `package cleanup`, contribute to a `decisions` set. Each decision must include `action`, `reason`, `priority`, `params`. Empty decisions = no action. Parker owns this contract.

7. **Trait-based interfaces for testability** — `ResourceDiscovery` and `CleanupExecutor` traits owned by Dallas, consumed by Parker, mocked by Hudson. All Azure calls go through mockable trait boundaries.

8. **Hard safety limits** — Max resources per run (default 50), max deletes per run (default 10), approval gate for deletes or large batches. Configurable but enforced in orchestrator.

9. **Audit logging is non-negotiable** — Every cleanup run serialized as structured JSON. Audit write failure blocks execution (no silent loss of destructive action records).

10. **Re-fetch before delete** — Dallas re-fetches resource before executing any destructive action to guard against stale data.

## Action Items

| Owner | Action |
|-------|--------|
| Parker | Spike Regorus crate API (`regorus` on crates.io) — confirm `add_policy`, `eval_rule`, `set_input` work as expected. Test `time.now_ns()` and other builtins needed for age-based policies. Report back within 1 day. |
| Parker | Define canonical data models in Rust: `Resource`, `CleanupAction`, `PolicyDecision`, `ActionResult`, `CleanupRun`. Use Dallas's `AzureResource` type as the base for `Resource`. |
| Parker | Implement `PolicyEngine` wrapper around Regorus with the `package cleanup` / `decisions` contract. Default-deny on all errors. |
| Parker | Implement orchestrator pipeline: Discover → Evaluate → (Approval Gate) → Execute → Audit Log. |
| Dallas | Spike Azure Resource Graph queries in Rust — confirm `azure_mgmt_resourcegraph` crate works or determine REST fallback needed. |
| Dallas | Implement `ResourceDiscovery` trait: `list_resources()` (returns Stream), `get_resource()`, `list_subscriptions()`. Use ARG as primary, ARM as fallback. |
| Dallas | Implement `CleanupExecutor` trait: `execute()` and `execute_batch()` with dry-run support, re-fetch guard, lock checking, LRO polling. |
| Dallas | Implement Azure auth via `DefaultAzureCredential` chain (Environment → ManagedIdentity → AzureCLI). |
| Dallas | Document required RBAC permissions in README. |
| Hudson | Set up Cargo project structure with `cargo test` infrastructure and `mockall` for trait mocking. |
| Hudson | Write dry-run safety test suite: mock `CleanupExecutor` panics on any mutating call when `dry_run=true`. |
| Hudson | Write default-deny test suite: policy evaluation errors → resource skipped, never cleaned up. |
| Hudson | Set up Rego policy test framework: `_test.rego` companion files for each policy, CI gate for policy changes. |
| Hudson | Create shared test fixtures: realistic Azure resource IDs, subscription IDs, resource metadata. |
| Ripley | Provision or identify a test Azure subscription for E2E tests. Define subscription allowlist for test safety. |
| Parker + Dallas | Finalize exact trait signatures (use Dallas's Rust types as base, Parker confirms Regorus input shape compatibility). |

## Notes

### Risks Raised

- **Rust Azure SDK maturity** (Dallas, 🔴): The `azure_sdk_for_rust` is beta with incomplete coverage and thin docs. Dallas will use ARM REST fallbacks via `reqwest` where SDK has gaps. Adds ~2 days of effort vs Python. Accepted risk — Regorus native integration is the harder dependency.

- **Regorus builtin coverage** (Parker, 🟡): `time.now_ns()` and time-related builtins may not be fully supported in Regorus. Parker will spike this day 1. If missing, inject `current_time_ns` as data from Rust side. Mitigation accepted.

- **`last_activity` population** (Parker, 🟡): Dallas needs to populate `last_activity` from Activity Log or metrics. If unreliable or missing, policies will misfire. Dallas confirmed `changed_time` from ARM is available but `last_activity` from Activity Logs requires additional API calls. Resolution: use `changed_time` as proxy for v1; `last_activity` from metrics is a v2 enhancement. Policies must handle `null` safely.

- **ARM throttling** (Dallas, 🔴): ~1200 reads/5min, ~200 writes/5min per subscription. Dallas will implement adaptive throttling with per-subscription token buckets and `Retry-After` header respect.

- **False positive deletion** (Hudson, 🔴): The #1 risk. A bad Rego policy matches active resources → production data loss. Mitigations: default-deny on errors, dry-run by default, approval gates for deletes, hard caps on deletes per run, re-fetch before delete.

- **Policy composability conflicts** (Parker, 🟡): Multiple policies fire → conflicting actions on same resource (one says DELETE, another says TAG). Resolution: highest priority wins; at same priority, most conservative action wins (TAG > DEALLOCATE > DELETE). Conflict resolution in Rust, not Rego.

- **Test environment contamination** (Hudson, 🟡): E2E tests against real Azure could hit production if misconfigured. Mitigation: subscription allowlist hardcoded in test infrastructure. E2E is opt-in only (`--features e2e`), never in default `cargo test`.

- **Audit log reliability** (Hudson, 🟡): If audit write fails after delete succeeds, record of destructive action is lost. Decision: audit write failure blocks further execution. Log must be confirmed written before proceeding to next action.

- **Resource locks** (Dallas, 🟡): Resources with `CanNotDelete` locks will fail on delete. Dallas will pre-check for locks and skip locked resources with a warning.

### Disagreements Resolved

**Language choice (Python vs Rust):** Parker strongly recommended Python for velocity and Azure SDK maturity. Dallas recommended Rust for native Regorus and type safety. Hudson's testing requirements (compile-time dry-run safety, type-state pattern) tipped the scale toward Rust. **Ripley's ruling: Rust.** Rationale: (1) destructive service demands type safety, (2) Regorus is the harder integration point, (3) Azure REST is well-documented and stable, (4) Python bindings are fragmented. Parker accepted with the note that we should spike Regorus Rust API first.

**Type-state for dry-run safety:** Hudson proposed compile-time enforcement (e.g., `ReadOnlyClient` vs `MutableClient` types). Parker noted this adds complexity. **Ruling: Explore but don't block.** Parker will evaluate during implementation. If it's clean, adopt it; if it adds too much ceremony, use runtime checks with comprehensive test coverage instead.

### Initial Resource Types (v1 scope)

| Resource Type | Orphan Signal |
|---|---|
| Unattached Disks | `diskState == "Unattached"` |
| Unassociated Public IPs | `ipConfiguration == null` |
| Unassociated NICs | `virtualMachine == null` |
| Stopped/Deallocated VMs | powerState deallocated > N days |
| Empty Resource Groups | resource count == 0 |
| Unattached NSGs | no subnet/NIC associations |
| Old Snapshots | `timeCreated` > threshold |
