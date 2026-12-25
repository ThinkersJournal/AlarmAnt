// SPDX-License-Identifier: MIT OR Apache-2.0
//! ROADMAP A15, the watchdog as the shipped binary wires it: `alarmant serve` on a scratch directory,
//! with no phone enrolled, so nothing can leave the machine (the raise stops at "no device", before
//! the push client). Silence from the watched PC must page exactly once.
//!
//! Real timers: the test takes a little under four minutes.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const PAGE: &str = "watchdog page could not be raised";

struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn silence_pages_once_from_the_served_binary() {
    let dir = tempfile::tempdir().unwrap();
    let account = dir.path().join("account.json");
    // Not a key: nothing is ever signed, because no push is attempted.
    std::fs::write(
        &account,
        r#"{"type":"service_account","project_id":"none","client_email":"none@example.invalid",
            "private_key":"unused","token_uri":"https://example.invalid/token"}"#,
    )
    .unwrap();

    let mut cmd = Command::new(env!("CARGO_BIN_EXE_alarmant"));
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("ALARMANT_") {
            cmd.env_remove(name);
        }
    }
    let started = Instant::now();
    let mut child = Kill(
        cmd.arg("serve")
            .env("ALARMANT_BIND", "127.0.0.1:0")
            .env("ALARMANT_ADMIN_ADDR", "127.0.0.1:0")
            .env("ALARMANT_API_KEY", "test-api-key-000000000000000000000000")
            .env("ALARMANT_PC_KEY", "test-pc-key-1111111111111111111111111")
            .env(
                "ALARMANT_ADMIN_KEY",
                "test-admin-key-2222222222222222222222",
            )
            .env(
                "ALARMANT_HEARTBEAT_KEY",
                "test-beat-key-33333333333333333333333",
            )
            .env("ALARMANT_SERVICE_ACCOUNT_FILE", &account)
            .env("ALARMANT_DATA_DIR", dir.path().join("state"))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );

    let stderr = child.0.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if tx.send((started.elapsed(), line)).is_err() {
                break;
            }
        }
    });

    // Three missed beats are 180 s; the tick is 5 s. Listen well past the first page for a second.
    let end = Duration::from_secs(230);
    let mut lines = Vec::new();
    while let Some(left) = end.checked_sub(started.elapsed()) {
        match rx.recv_timeout(left) {
            Ok(line) => lines.push(line),
            Err(mpsc::RecvTimeoutError::Timeout) => break,
            Err(mpsc::RecvTimeoutError::Disconnected) => panic!("the server stopped: {lines:?}"),
        }
    }

    let pages: Vec<_> = lines.iter().filter(|(_, l)| l.contains(PAGE)).collect();
    assert_eq!(pages.len(), 1, "exactly one page: {lines:?}");
    assert!(
        pages[0].0 >= Duration::from_secs(179),
        "paged before three beats were missed: {lines:?}"
    );
}
