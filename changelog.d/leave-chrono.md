kind: Changed
---
- `synapsed-client` moves from 6.0.0-rc.279 to rc.280 (lock also: `synapse` and `synapse-security` rc.280). chrono, `iana-time-zone`, `iana-time-zone-haiku` and `android_system_properties` leave the lock file.
- The `deny.toml` ignore of RUSTSEC-2026-0543 (chrono unmaintained) is removed (ROADMAP row A14).
