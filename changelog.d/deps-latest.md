kind: **BREAKING**: httpant 0.10 in the public API; direct dependencies on their newest versions
---
Direct dependencies moved to their newest crates.io versions: `httpant-client` and `httpant-server` 0.7.10 to 0.10.10,
`persistant` 0.21.0 to 0.30.21, `synapsed-client` 6.0.0-rc.280 to 6.0.0-rc.295, `windows` 0.62.2 to 0.101.0, `tokio` 1.54.1
to 1.55.0, `rcgen` 0.14.10 to 0.14.12 and `getrandom` 0.4.3 to 0.4.4.

Breaking: the library's route functions take and return `httpant_server::Server` and `RunningServer`, so a caller must use
httpant 0.10. From httpant's changelog, what reaches this service: the `tls` and `https` features use the `aws-lc-rs`
provider instead of `ring` and prefer `X25519MLKEM768` (0.10.0); a server holds at most 10,000 connections by default and,
on Unix, raises the open-file soft limit to fit them, refusing to start if the hard limit cannot (0.7.15); a `1xx` status
from a handler is answered as `500` (0.9.0). Building with these versions needs Rust 1.98.
