kind: A6: the daily self-test runs in `alarmant serve`
---
- A6: `ALARMANT_SELFTEST_AT` (`HH:MM` UTC) turns the daily self-test on, with `ALARMANT_SELFTEST_DEADLINE_MINUTES` (default 60). It raises an ordinary alert to the first contact, never escalates, and keeps its state in `selftest.json`. **A failed self-test is only logged on standard error**; nobody is actively told. New: `selftest::LogNotifier`, `Schedule::parse`, `persist::PersistedSelfTest`, `serve::selftest_loop`. Tested with fake transports and a simulated clock; not run live.
