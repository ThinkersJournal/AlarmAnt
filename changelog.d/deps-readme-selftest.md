kind: android pins on their newest stable versions, README for a first-time reader, self-test pinned
---
AGP 9.5.0 to 9.5.3, Gradle wrapper 9.8.2 to 9.9.4 (checksum re-pinned from services.gradle.org), firebase-bom 35.1.0 to 35.3.0, core-ktx 1.19.1 to 1.20.0, activity-ktx 1.13.0 to 1.13.1, google-services plugin 4.5.0 to 4.6.0, org.json 20250517 to 20261213. Versions read from dl.google.com maven, Maven Central and services.gradle.org on 2026-12-26. Held: androidx test runner 1.7.0 and ext-junit 1.3.0 (newer lines are alpha only).

The README now names the pieces, the server settings with their defaults (ALARMANT_BIND, DATA_DIR, SERVICE_ACCOUNT_FILE, the keys, ALARMANT_MINUTES), how a sender raises an alert, the first-run order and `enroll --contact first|second`, where the self-test failure is logged, and drops internal jargon. Settings read from `src/main.rs`, the route from `src/routes.rs`; none are new behaviour. Found by a fresh-eyes reader trial (round 1: 34 reported gaps, 23 verified real). The README and ROADMAP A6 now say what the daily self-test does: it pushes the first contact's phone only and starts no escalation timer. A new test, `a_self_test_pushes_the_first_phone_once_and_starts_no_timer`, pins it (red under a second push and under a registered timer).

One new Rust test and no behaviour change in the Rust code.
