kind: README for a first-time reader
---
The README now names the pieces, the server settings with their defaults (ALARMANT_BIND, DATA_DIR, SERVICE_ACCOUNT_FILE, the keys, ALARMANT_MINUTES), how a sender raises an alert, the first-run order and `enroll --contact first|second`, where the self-test failure is logged, and drops internal jargon. Settings read from `src/main.rs`, the route from `src/routes.rs`; none are new behaviour. Found by a fresh-eyes reader trial (round 1: 34 reported gaps, 23 verified real). No Rust change.
