### 2026-02-12: Default-deny on policy errors
**By:** Ripley
**What:** Any Regorus/policy evaluation error or empty result must default to NO-ACTION (skip the resource). Never default to allow-cleanup.
**Why:** A policy syntax error, Regorus bug, or unexpected input shape must never cascade into resource deletion. This is the single most important safety invariant of the system. Every failure mode defaults to inaction, never to destruction.
