# Ripley — History

## Project Context (Day 1)

**User:** Sandeep Bansal  
**Project:** Azure resource cleanup service with Regorus rule engine  
**Stack:** Azure SDK, Regorus  
**What it does:** Automated cleanup of orphaned Azure resources using a rule-based system for resource management

## Learnings

### 2026-02-12 — Design Review Decisions

- **Language: Rust** — Chosen over Python despite Azure SDK maturity trade-off. Regorus native integration and type safety for destructive operations were decisive. Python bindings fragmented across multiple PyPI packages.
- **Default-deny on policy errors** — Hard architectural constraint. Any Regorus failure → skip resource, never delete. This is the #1 safety invariant.
- **Dry-run by default** — All runs default to `dry_run=true`. Production mutations require explicit `--live` flag.
- **Azure Resource Graph primary** — ARG for cross-subscription discovery (KQL, fast), ARM as fallback.
- **Single-tenant, multi-subscription for v1** — Multi-tenant deferred to avoid auth complexity.
- **Rego policy contract** — `package cleanup`, `decisions` set, each decision has `action/reason/priority/params`. Multiple policies compose via union. Conflict resolution: highest priority wins, then most conservative action (TAG > DEALLOCATE > DELETE).
- **Trait-based interfaces** — `ResourceDiscovery` and `CleanupExecutor` traits. Dallas implements, Parker consumes, Hudson mocks. All Azure calls go through these boundaries.
- **Safety limits** — Max 50 resources/run, max 10 deletes/run, approval gate for deletes, re-fetch before delete, resource lock pre-check.
- **Audit logging blocks execution** — If audit write fails, system stops. No silent loss of destructive action records.

### Interface Contracts Agreed

- `ResourceDiscovery::list_resources(filter) -> Stream<Result<Resource, Error>>` — returns async stream, handles pagination internally
- `ResourceDiscovery::get_resource(id) -> Result<Resource, Error>` — single resource lookup
- `CleanupExecutor::execute(action, dry_run) -> Result<CleanupResult, Error>` — single action with dry-run flag
- `CleanupExecutor::execute_batch(actions, dry_run, max_concurrent) -> Vec<Result>` — batch with concurrency control
- Policy evaluation: `PolicyEngine::evaluate(resource) -> Vec<PolicyDecision>` — Regorus wrapper, default-deny on error

### Conventions Established

- Every `.rego` policy file gets a `_test.rego` companion
- `mockall` for trait mocking in tests
- E2E tests opt-in via `--features e2e`, never in default `cargo test`
- Subscription allowlist for test safety
- Type-state pattern for dry-run (explore, don't block on it)
