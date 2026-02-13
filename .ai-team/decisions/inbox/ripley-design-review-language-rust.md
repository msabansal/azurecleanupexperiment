### 2026-02-12: Language choice — Rust
**By:** Ripley
**What:** The Azure cleanup service will be written in Rust.
**Why:** Regorus is Rust-native (zero FFI overhead), the Python bindings are fragmented across multiple PyPI packages with uncertain maintenance, and this service executes destructive operations (delete cloud resources) where compile-time type safety provides meaningful protection. Dallas will bridge Azure SDK gaps with ARM REST calls via `reqwest`. The velocity trade-off vs Python is accepted because correctness matters more than speed-to-first-commit for a destructive automation tool.
