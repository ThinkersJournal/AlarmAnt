kind: dependencies: synapsed-client rc.279; chrono advisory ignore renewed once
---
`synapsed-client` 6.0.0-rc.266 -> rc.279 (lock also: `synapse` and `synapse-security` rc.279, `auto-discovery` 0.3.6, `redb` 5.0.1). The RUSTSEC-2026-0543 (chrono unmaintained) ignore in `deny.toml` is renewed once, to 2027-01-16 (PM, CireSnave 2026-12-04, board 553 A). With only that ignore removed, `cargo deny check advisories` still fails: chrono arrives through `synapsed-client`, `synapse-security` and `synapse`. ROADMAP row A14: drop it when synapse publishes the chrono-free client.
