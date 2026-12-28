kind: **BREAKING**: httpant 0.11 in the public API; android pins on their newest stable versions, README for a first-time reader, self-test described
---
AGP 9.5.0 to 9.5.3, Gradle wrapper 9.8.2 to 9.9.4 (checksum re-pinned from services.gradle.org), firebase-bom 35.1.0 to 35.3.0, core-ktx 1.19.1 to 1.20.0, activity-ktx 1.13.0 to 1.13.1, google-services plugin 4.5.0 to 4.6.0, org.json 20250517 to 20261213. Versions read from dl.google.com maven, Maven Central and services.gradle.org on 2026-12-26. Held: androidx test runner 1.7.0 and ext-junit 1.3.0 (newer lines are alpha only). work-runtime-ktx 2.12.0 and junit 4.13.2 were already newest stable (read 2026-12-27).

The README now names the pieces, the server settings with their defaults (ALARMANT_BIND, DATA_DIR, SERVICE_ACCOUNT_FILE, the keys, ALARMANT_MINUTES), how a sender raises an alert, the first-run order and `enroll --contact first|second`, where the self-test failure is logged, and drops internal jargon. Settings read from `src/main.rs`, the route from `src/routes.rs`; none are new behaviour. Found by a fresh-eyes reader trial (round 1: 34 reported gaps, 23 verified real). The install line now names Rust 1.98 and building from the clone, and the rate-limit and escalation-timing sentences match the code. The self-test is described as sending one push to the first contact. The earlier wording that the self-test proves the whole chain was incorrect.

One new Rust test and no behaviour change in the Rust code.

`httpant-client` and `httpant-server` 0.10.10 to 0.11.1. Breaking: the library's route functions take and return `httpant_server::Server` and `RunningServer`, so a caller must use httpant 0.11. `cargo clippy --all-targets` printed no warnings and `cargo test` passed.
