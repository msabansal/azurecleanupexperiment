### 2026-02-12: Rego policy contract — package cleanup / decisions set
**By:** Ripley
**What:** All cleanup Rego policies must use `package cleanup` and contribute to a `decisions` set. Each decision is an object with `action` (delete|deallocate|tag), `reason` (string), `priority` (int), and `params` (object). Empty decisions set = no action for that resource.
**Why:** A uniform contract allows multiple policy files to compose (union of all decisions), enables conflict resolution in Rust (highest priority wins, most conservative action wins at same priority), and makes policies independently testable with `_test.rego` companions.
