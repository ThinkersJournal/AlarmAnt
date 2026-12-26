# AlarmAnt

An emergency alert that cannot be ignored. A program of yours raises an alert; AlarmAnt pushes it to a person's Android phone, where the app plays an alarm on the alarm volume stream at maximum, shows a full-screen alert, and repeats until the person taps Acknowledge. If nobody acknowledges within `ALARMANT_MINUTES` (default 5) it escalates: after `ALARMANT_MINUTES` to the second person's phone, after twice that to the Windows PC alarm, and after three times that the alert is marked unresolved and nothing more is sent. An acknowledgement ends the alert. A daily self-test proves the whole chain still works. Pushes go through Firebase Cloud Messaging, so you need a Firebase project with a service-account key. Install the Rust binaries (`alarmant`, `alarmant-pc`, `alarmant-bridge`) with `cargo install alarmant` (Rust 1.85 or newer).

Status: pre-release, not yet run live end to end. Tests pass in CI (Rust unit tests; Android build, lint, unit and emulator tests), but nothing has been run against a real Firebase project or a real phone yet. The crate is published on crates.io as `alarmant` (newest 0.5.4, checked 2026-12-26).

## The pieces

- **Server**: the `alarmant` binary, run as `alarmant serve`. It takes alerts, pushes them, runs the escalation timer and the self-test.
- **Sender**: any program of yours. It raises an alert with `POST /alert` on the server: header `Authorization: Bearer <ALARMANT_API_KEY>`, JSON body `{"title":"...","body":"..."}`; the answer is 202 with `{"alert_id":"..."}`.
- **Android app** (`android/`): installed on each person's phone. It is not on the Play Store: build and install the APK as `android/SIDELOAD.md` says (Android 8.0 or newer). The app learns your Firebase project from `android/app/google-services.json`, which you download for the app id `com.thinkersjournal.alarmant` and place there before building. To enrol, paste the enrolment link (`alarmant://enroll?...`) into the app's setup screen and tap Register; that screen also lists the permissions the app needs, each marked OK or MISSING. The first contact and the second contact each enrol their own phone.
- **PC alarm** (`alarmant-pc`, Windows only, optional): the last step of the chain. It needs `ALARMANT_PC_SERVER` (the server's `https://` address), `ALARMANT_PC_KEY` (the same value the server has) and, for a self-signed server, `ALARMANT_PC_SERVER_CERT_FILE` (a copy of the server's `tls-cert.pem`).
- **Watchdog and bridge** (optional, see below), and the roadmap in `ROADMAP.md`.

## Setting up the server

Settings are environment variables; keys are read from the environment (or a file for the admin key), never from arguments, and are never printed. `alarmant serve` needs:

- `ALARMANT_BIND`: the public address and port to listen on, for example `0.0.0.0:8443`. There is no default.
- `ALARMANT_DATA_DIR`: where it keeps its state (and the certificate files below); it is created if missing.
- `ALARMANT_SERVICE_ACCOUNT_FILE`: the Firebase project's service-account JSON file.
- `ALARMANT_API_KEY` (the sender's key), `ALARMANT_PC_KEY` (the PC alarm's key) and `ALARMANT_ADMIN_KEY` or `ALARMANT_ADMIN_KEY_FILE` (the key for `enroll`, `revoke` and `watchdog pause`; those commands reach the server on its loopback address, `127.0.0.1:9100` unless `ALARMANT_ADMIN_ADDR` says otherwise, so run them on the server's machine). Choose the values yourself; each key must be at least 32 characters, and if both `ALARMANT_ADMIN_KEY_FILE` and `ALARMANT_ADMIN_KEY` are set the file is used. `alarmant serve` also opens the loopback admin address itself. Which command needs what: `enroll` and `revoke` need the admin key (and `ALARMANT_ADMIN_ADDR` if you changed it); `enroll` also needs `ALARMANT_PUBLIC_URL` to print a full link, plus the self-signed variables below when you use a self-signed certificate; `watchdog pause` needs the admin key. All of them need the server already running.

Optional: `ALARMANT_MINUTES` (the wait before each escalation step, 1 to 120, default 5), `ALARMANT_RATE_PER_HOUR` and `ALARMANT_RATE_PER_DAY` (alerts one key may raise; default 6 and 20; a wrong key is refused with 401 and an alert over the limit with 429, and no push is sent; the daily self-test does not go through `POST /alert` and is not counted).

Order of a first run: set the settings and TLS (next section), start `alarmant serve`, run `alarmant enroll --contact first` and `alarmant enroll --contact second` once each, open each printed link on that person's phone with the app installed, then raise a test alert with `POST /alert`.

## Enrolling a phone

The app accepts only an `https://` server address (the enrolment code and the ack token must not cross a network in the clear). The server serves HTTPS itself when given `ALARMANT_TLS_CERT_FILE` and `ALARMANT_TLS_KEY_FILE` (a PEM chain and key; use a publicly trusted one, as the phone then uses its system trust store), or sits behind a TLS proxy.

On a home LAN with no public certificate, make a self-signed one. On the server set `ALARMANT_TLS_SELF_SIGNED_NAMES` (the server's IP and/or host name, comma-separated): the server makes `tls-cert.pem`, `tls-key.pem` and `tls-names.txt` once in `ALARMANT_DATA_DIR`. Then run `alarmant enroll --contact first|second` with the same `ALARMANT_TLS_SELF_SIGNED_NAMES` and `ALARMANT_DATA_DIR` plus `ALARMANT_PUBLIC_URL` (the `https://` address the phone will use, for example `https://192.168.1.10:8443`, with a host that is in the names): it prints a link with the certificate's SHA-256, and the phone accepts only that certificate. Without the names variable `enroll` prints a link with no certificate hash, which the phone refuses for a self-signed server (with a publicly trusted certificate a link needs no hash, but still needs `ALARMANT_PUBLIC_URL`). The certificate is valid from 1975-01-01 to 4096-01-01 (the generator's defaults, read in `rcgen` 0.14.12 `certificate.rs`), so it does not expire in practice.

Changing the names later is refused until you delete the three files; phones must then enrol again with a new link (`alarmant revoke --contact first|second` revokes a contact's enrolment). The PC alarm program trusts the same certificate through `ALARMANT_PC_SERVER_CERT_FILE`. On Windows the data directory is not made owner-only for you: keep it private to the operator. A phone enrolled over `http://` before 0.3.0 must enrol again with an https link.

The Android app needs battery optimisation switched off for that one app (in the phone's settings for the app), or it may stop waking; if it does, the next daily self-test goes unacknowledged and the failure shows in the server log (below). Not yet run on a real phone.

## Daily self-test

The self-test is off unless you set, on the server, `ALARMANT_SELFTEST_AT=HH:MM` (UTC); it then raises a self-test alert once a day through the normal chain; `ALARMANT_SELFTEST_DEADLINE_MINUTES` (default 60) is how long it may stay unacknowledged before it counts as failed. A failed self-test is only logged, on the server's standard error as a line starting `alarmant: self-test failed` (or `could not be raised`): nobody is actively told, so read the log.

## Watchdog and the Synapse bridge (not run live)

The server turns the watchdog on with `ALARMANT_HEARTBEAT_KEY`: a program that should be alive posts `POST /heartbeat` with that key every 60 seconds (a JSON body such as `{"synapse":"up","canary":"ok","bridge":"up"}`), and silence pages through the normal chain on fixed deadlines (no learning): 3 missed or bad beats in a row page, 3 good beats in a row clear, nothing pages again for 30 minutes after an acknowledgement, and at most 2 pages go out an hour. The key must differ from the API, PC and admin keys and can post heartbeats and nothing else. A planned stop is announced with `alarmant watchdog pause --minutes N` (1 to 60; audited as a line `alarmant: watchdog paused for N min` on the server's standard error), run on the server's machine with the admin key. `alarmant-bridge` runs beside `synapsed` (the Synapse message daemon) and needs `SYNAPSE_HOME`, `ALARMANT_BRIDGE_SERVER` (an `https://` address), `ALARMANT_BRIDGE_KEY` and `ALARMANT_BRIDGE_STATE_DIR`; optional `ALARMANT_BRIDGE_ROLE` (default `alarmant-bridge`; it refuses `alarmant`, the role of the AlarmAnt development session, because claiming it ends that session), `ALARMANT_BRIDGE_ACCOUNT` (the Synapse account name; default `ciresnave`) and `ALARMANT_BRIDGE_SERVER_CERT_FILE` (a pinned self-signed certificate). Detail: `docs/SYNAPSE-ADAPTER.md`.

## What this README does not cover

Creating the Firebase project and its service-account key (read Google's Firebase Cloud Messaging documentation), and running `alarmant serve` as a long-lived service (use your operating system's service manager, and send its standard error to a log you read).

Shared by many of the author's projects (CireSnave, 2026-10-26: "Many of our projects will likely need that", about an alert that cannot be ignored).

Licence: MIT OR Apache-2.0.
