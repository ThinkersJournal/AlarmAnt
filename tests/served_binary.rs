// SPDX-License-Identifier: MIT OR Apache-2.0
//! ROADMAP A15, the watchdog as the shipped binary wires it: `alarmant serve` on a scratch directory,
//! with no phone enrolled, so nothing can leave the machine (the raise stops at "no device", before
//! the push client). Silence from the watched PC must page exactly once.
//!
//! Real timers: the silence test takes a little under four minutes. The pause audit test is quick.

use std::io::{BufRead, BufReader, Read};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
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

const ADMIN_KEY: &str = "test-admin-key-2222222222222222222222";

/// The shipped binary with no `ALARMANT_*` setting inherited from whoever runs the tests.
fn alarmant() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_alarmant"));
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("ALARMANT_") {
            cmd.env_remove(name);
        }
    }
    cmd
}

/// `alarmant serve` on a scratch directory, watchdog on, stderr piped.
fn serve(dir: &Path, admin_addr: &str, extra: &[(&str, &str)]) -> Kill {
    let account = dir.join("account.json");
    // Not a key: nothing is ever signed, because no push is attempted.
    std::fs::write(
        &account,
        r#"{"type":"service_account","project_id":"none","client_email":"none@example.invalid",
            "private_key":"unused","token_uri":"https://example.invalid/token"}"#,
    )
    .unwrap();
    Kill(
        alarmant()
            .arg("serve")
            .env("ALARMANT_BIND", "127.0.0.1:0")
            .env("ALARMANT_ADMIN_ADDR", admin_addr)
            .env("ALARMANT_API_KEY", "test-api-key-000000000000000000000000")
            .env("ALARMANT_PC_KEY", "test-pc-key-1111111111111111111111111")
            .env("ALARMANT_ADMIN_KEY", ADMIN_KEY)
            .env(
                "ALARMANT_HEARTBEAT_KEY",
                "test-beat-key-33333333333333333333333",
            )
            .env("ALARMANT_SERVICE_ACCOUNT_FILE", &account)
            .env("ALARMANT_DATA_DIR", dir.join("state"))
            .envs(extra.iter().copied())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    )
}

/// `alarmant watchdog pause --minutes N`, the shipped client.
fn pause(admin_addr: &str, key: &str, minutes: &str) -> bool {
    alarmant()
        .args(["watchdog", "pause", "--minutes", minutes])
        .env("ALARMANT_ADMIN_ADDR", admin_addr)
        .env("ALARMANT_ADMIN_KEY", key)
        .output()
        .unwrap()
        .status
        .success()
}

/// README: an accepted pause is audited, one line on standard error; a refused one writes none.
#[test]
fn an_accepted_pause_is_audited_by_the_served_binary() {
    let dir = tempfile::tempdir().unwrap();
    // A port that was free a moment ago: the server does not say which port it took.
    let addr = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    let mut child = serve(dir.path(), &addr, &[]);
    let started = Instant::now();
    while TcpStream::connect(&addr).is_err() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the admin server never listened"
        );
        std::thread::sleep(Duration::from_millis(100));
    }

    assert!(!pause(&addr, "test-admin-key-9999999999999999999999", "5"));
    assert!(!pause(&addr, ADMIN_KEY, "61"));
    assert!(pause(&addr, ADMIN_KEY, "7"));

    let _ = child.0.kill();
    let mut text = String::new();
    child
        .0
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    let audit: Vec<_> = text
        .lines()
        .filter(|l| l.contains("watchdog paused"))
        .collect();
    assert_eq!(audit, ["alarmant: watchdog paused for 7 min"], "{text}");
}

/// README: with a self-signed pair, `alarmant enroll` prints a link with the certificate's SHA-256.
#[test]
fn enroll_prints_the_link_with_the_pin_of_the_served_certificate() {
    let dir = tempfile::tempdir().unwrap();
    let addr = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    let mut child = serve(
        dir.path(),
        &addr,
        &[("ALARMANT_TLS_SELF_SIGNED_NAMES", "127.0.0.1")],
    );
    // The "serving" line comes after the pair is on disk and both servers are up.
    let mut stderr = BufReader::new(child.0.stderr.take().unwrap()).lines();
    assert!(
        stderr
            .by_ref()
            .map_while(Result::ok)
            .any(|l| l.contains("alarmant: serving")),
        "the server never said it was serving"
    );

    let data = dir.path().join("state");
    let out = alarmant()
        .args(["enroll", "--contact", "first"])
        .env("ALARMANT_ADMIN_ADDR", &addr)
        .env("ALARMANT_ADMIN_KEY", ADMIN_KEY)
        .env("ALARMANT_PUBLIC_URL", "https://127.0.0.1:8443")
        .env("ALARMANT_DATA_DIR", &data)
        .env("ALARMANT_TLS_SELF_SIGNED_NAMES", "127.0.0.1")
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{text}");
    let pin =
        alarmant::tls::fingerprint_hex(&std::fs::read(data.join("tls-cert.pem")).unwrap()).unwrap();
    assert!(
        text.contains("alarmant://enroll?u=") && text.contains(&format!("&f={pin}")),
        "no pinned link: {text}"
    );
}

#[test]
fn silence_pages_once_from_the_served_binary() {
    let dir = tempfile::tempdir().unwrap();
    let started = Instant::now();
    let mut child = serve(dir.path(), "127.0.0.1:0", &[]);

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
