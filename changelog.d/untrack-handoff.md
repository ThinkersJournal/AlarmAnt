kind: Changed
---
- PersistAnt (`persistant`) moves from 0.17.12 to 0.19.0. AlarmAnt opens no database (only the file-system store, `src/persist.rs`), so the 0.19.0 TLS-by-default change does not apply; no code change.
- The lane working note HANDOFF.md is no longer tracked.
