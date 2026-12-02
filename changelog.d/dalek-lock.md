kind: curve25519-dalek 5.1.0 (RUSTSEC-2026-0620)
---
`Cargo.lock` only: `cargo update -p curve25519-dalek` 5.0.0 -> 5.1.0 per the PM task, no ignore line added. Verified at this branch: `cargo check --all-targets` passes, `cargo deny check advisories` reports ok, `cargo audit` lists only the already-ignored RUSTSEC-2026-0543 (chrono) and no RUSTSEC-2026-0620. The only tracked lock file is the root `Cargo.lock`.
