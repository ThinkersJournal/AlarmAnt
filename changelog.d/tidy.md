kind: lock and lint tidy
---
Lock: pin-project-lite 0.2.17 (yanked) -> 0.2.19. Every `allow` attribute now states its reason (portfolio GOV-010). ROADMAP A17 updated: the bridge already wires the canary and heartbeat (not run live).
 ROADMAP A14 states the fallback if synapse has no chrono-free client: our own by 2027-01-09. All three binaries answer `--help` and `--version` and exit 2 on arguments they do not know (usage errors of `alarmant` were exit 1).
Breaking: `heartbeat_body` and `HeartbeatClient::post` take `Link` and `Echo` instead of two bools.
