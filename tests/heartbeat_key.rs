// SPDX-License-Identifier: MIT OR Apache-2.0
//! README claim: the heartbeat key is a key of its own. `alarmant serve` must refuse to start when
//! it equals any other key, and start when it does not (the control). No phone is enrolled, so
//! nothing leaves the machine.

use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const API: &str = "test-api-key-000000000000000000000000";
const PC: &str = "test-pc-key-1111111111111111111111111";
const ADMIN: &str = "test-admin-key-2222222222222222222222";
const BEAT: &str = "test-beat-key-33333333333333333333333";

struct Kill(Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts `serve` with this heartbeat key and waits up to `wait` for it to stop on its own.
/// `Some((success, stderr))` if it stopped, `None` if it was still running.
fn serve_with(beat: &str, wait: Duration) -> Option<(bool, String)> {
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
    let mut child = Kill(
        cmd.arg("serve")
            .env("ALARMANT_BIND", "127.0.0.1:0")
            .env("ALARMANT_ADMIN_ADDR", "127.0.0.1:0")
            .env("ALARMANT_API_KEY", API)
            .env("ALARMANT_PC_KEY", PC)
            .env("ALARMANT_ADMIN_KEY", ADMIN)
            .env("ALARMANT_HEARTBEAT_KEY", beat)
            .env("ALARMANT_SERVICE_ACCOUNT_FILE", &account)
            .env("ALARMANT_DATA_DIR", dir.path().join("state"))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );

    let started = Instant::now();
    while started.elapsed() < wait {
        if let Some(status) = child.0.try_wait().unwrap() {
            let mut err = String::new();
            child
                .0
                .stderr
                .take()
                .unwrap()
                .read_to_string(&mut err)
                .unwrap();
            return Some((status.success(), err));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    None
}

#[test]
fn serve_refuses_a_heartbeat_key_that_equals_another_key() {
    for other in [API, PC, ADMIN] {
        let (success, err) = serve_with(other, Duration::from_secs(20))
            .expect("serve kept running with a shared heartbeat key");
        assert!(!success);
        assert!(err.contains("must differ from the other keys"), "{err}");
        assert!(!err.contains(other), "the key is in the message");
    }
    assert_eq!(serve_with(BEAT, Duration::from_secs(5)), None, "control");
}
