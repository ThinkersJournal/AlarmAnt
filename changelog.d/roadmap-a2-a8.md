kind: tests and docs: the watchdog is run from the served binary; ROADMAP rows A2 and A8 match what is built
---
ROADMAP rows A2 and A8 said "open" although the sender, the acknowledge endpoint, the Android CI and the release
workflow are on `main`. `ANDROID-RELEASE.md` now says that the dry run passed (2026-11-26) and the tag path has not run.
New test `tests/served_binary.rs` starts `alarmant serve` on a scratch directory with no phone enrolled and requires
exactly one watchdog page for a silent PC, not before 180 s; it takes about four minutes. No library or binary code changed.
