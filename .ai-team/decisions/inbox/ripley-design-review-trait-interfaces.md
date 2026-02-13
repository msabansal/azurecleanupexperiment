### 2026-02-12: Trait-based interfaces for Azure integration
**By:** Ripley
**What:** All Azure interactions go through two traits: `ResourceDiscovery` (list_resources as Stream, get_resource, list_subscriptions) and `CleanupExecutor` (execute, execute_batch with dry_run flag). Dallas implements, Parker consumes, Hudson mocks.
**Why:** Trait boundaries enable independent development (Parker and Dallas work in parallel), comprehensive test mocking (Hudson can verify dry-run safety without Azure), and future extensibility (swap Azure for another cloud provider behind the same traits).
