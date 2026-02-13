### 2026-02-12: Dry-run by default
**By:** Ripley
**What:** All cleanup runs default to `dry_run=true`. Production mutations require an explicit `--live` flag.
**Why:** Accidental deletion is the highest-impact failure mode. Making dry-run the default ensures users see what would happen before committing. Combined with approval gates for deletes and hard caps on resources-per-run, this forms a defense-in-depth safety model.
