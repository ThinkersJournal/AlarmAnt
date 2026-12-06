kind: Changed
---
- `synapsed-client` moves from 6.0.0-rc.279 to rc.280 (lock also: `synapse` and `synapse-security` rc.280). chrono, `iana-time-zone`, `iana-time-zone-haiku` and `android_system_properties` leave the lock file.
- The `deny.toml` ignore of RUSTSEC-2026-0543 (chrono unmaintained) is removed (ROADMAP row A14).
- `persistant` moves from 0.19.0 to 0.21.0. Its breaking changes (chrono dropped from `persistant-sqlx` in 0.20.0; `unisql` 0.28.0 in 0.21.0) are in features AlarmAnt does not enable; no code change was needed.
