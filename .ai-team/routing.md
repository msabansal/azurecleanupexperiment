# Routing Table

This file defines which agent handles which type of work.

| Domain | Agent | Examples |
|--------|-------|----------|
| Architecture, code review, scope decisions | Ripley | "Review the design", "Is this approach right?", "Should we add X?" |
| Rule engine, Regorus integration, core service logic | Parker | "Implement rule evaluation", "Add policy engine", "Core cleanup logic" |
| Azure SDK, resource management, cloud APIs | Dallas | "Connect to Azure", "Query resources", "Azure authentication" |
| Tests, quality, validation, edge cases | Hudson | "Write tests for X", "Test edge cases", "Validate cleanup behavior" |
| Decisions, logs, cross-agent updates | Scribe | (automatic — never user-facing) |
| Work queue, backlog, keep-alive | Ralph | "Ralph, go", "Keep working", "What's on the board?" |

**Routing philosophy:** When in doubt, Ripley triages. For multi-domain work, spawn relevant agents in parallel.
