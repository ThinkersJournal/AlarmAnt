# README claims census

Each claim in `README.md` with the test that holds it, or `untested`. The first rows were read from the sources on 2026-12-25 (branch of 6624a96), the later ones on 2026-12-26 and 2026-12-27; not every sentence of the rewritten README has a row yet; names were read, and whether each test turns red when its claim breaks is a separate check.

| Area | Claim | Test |
|---|---|---|
| Alert | A sender raises a high-priority push | `body_is_a_high_priority_data_message_without_a_notification_block`, `signs_in_then_posts_the_alert_with_the_bearer_token` |
| Alert | The app plays on the alarm stream at maximum | `startPlaysOnAlarmStreamAtMaxAndRecordsTheAlert` (emulator) |
| Alert | It shows a full-screen alert | `notificationUsesTheAlarmChannelAndFullScreenIntent` (the intent is set; that a locked phone shows it is untested: it needs a hand check on a real phone, not done) |
| Alert | It repeats until Acknowledge | `theAlarmIsStillSoundingAfterTheToneWouldHaveEnded` (emulator; asserts the player is set to loop, and failed with `isLooping = false`, 2026-12-27. Listening alone passed with that break, so it does not by itself show the repeat); stopping: `alarmActivityBlocksBackAndAcknowledgeFinishesAndStopsTheAlarm` |
| Alert | Unacknowledged in time, it escalates to a second person | `timer_escalates_to_second_app_then_pc_and_an_ack_ends_it` |
| Self-test | A daily self-test, `ALARMANT_SELFTEST_AT=HH:MM` UTC, deadline default 60 | `the_schedule_settings_are_parsed_strictly`, `raises_once_per_day_with_the_fixed_text` |
| Self-test | A failed self-test is only logged | `a_missed_self_test_is_only_noted_and_never_escalates` |
| Status | Not run live, no real Firebase project or phone | untested: it states what has not happened |
| Status | Rust tests and Android build, lint, unit and emulator tests pass in CI | CI run 51701947685 on `main` 6624a96 |
| Enrolment | The app accepts only an `https://` address | `malformedLinksAreRejected`, `anOldHttpEnrolmentIsNotRegistered` |
| Enrolment | The server serves HTTPS from a certificate and key file | `a_matching_pair_builds_an_acceptor`, `the_acceptor_binds_a_listener` |
| Enrolment | With a public certificate the phone uses the system trust store | `withoutAPinTheSystemTrustStoreStaysInForce` |
| Enrolment | The server can sit behind a TLS proxy | untested: the proxy is outside this repository; no hand check done |
| Enrolment | A self-signed pair is made once | `a_self_signed_pair_is_made_once_and_reused_with_the_same_fingerprint` |
| Enrolment | `enroll` prints a link with the certificate's SHA-256 | `the_link_encodes_the_base_and_adds_the_pin_only_when_given`, `the_operator_link_needs_https_and_pins_only_a_self_signed_pair` `enroll_prints_the_link_with_the_pin_of_the_served_certificate` |
| Enrolment | The phone accepts only that certificate | `aDifferentValidCertificatesFingerprintIsRefused`, `anotherValidCertificateIsRefusedAsAPinMismatch` |
| Enrolment | Changed names are refused until the files are deleted | `changed_names_are_refused_not_served_with_the_old_certificate` (deleting and enrolling again: untested, no hand check done) |
| Enrolment | The PC program trusts the same certificate | `a_self_signed_server_is_trusted_only_with_its_own_certificate` |
| Enrolment | On Windows the data directory is not made owner-only | untested for the directory: it states a protection that is absent; the key file itself: `the_private_key_is_readable_by_the_current_user_only_on_windows` |
| Enrolment | A phone enrolled over `http://` must enrol again | `anOldHttpEnrolmentIsNotRegistered` |
| Watchdog | `ALARMANT_HEARTBEAT_KEY` turns it on | `the_heartbeat_route_exists_only_when_the_watchdog_is_configured` |
| Watchdog | The heartbeat key must differ from every other key | `serve_refuses_a_heartbeat_key_that_equals_another_key` |
| Watchdog | The heartbeat key can post heartbeats and nothing else | `the_heartbeat_key_opens_no_other_route` (public routes; fails on `POST /alert` when the heartbeat key is made the API key) |
| Watchdog | Fixed deadlines, no learning | `two_missed_beats_page_nothing_and_the_third_pages_once`; "no learning" is untested: an absence, the deadlines are constants in `src/watchdog.rs` |
| Watchdog | A pause is 1 to 60 minutes and needs the admin key | `a_pause_is_bounded_holds_pages_and_restarts_the_clock_when_it_ends`, `the_pause_route_checks_the_key_then_the_range_and_pauses` |
| Watchdog | A pause is audited | `an_accepted_pause_is_audited_by_the_served_binary` (a line on standard error) |
| Bridge | `alarmant-bridge` needs the listed settings | untested: read in `src/bin/alarmant-bridge.rs`; a test would start the bridge program, which is not done on a machine where another session holds a Synapse role |
| Bridge | The role defaults to `alarmant-bridge` and `alarmant` is refused | `the_bridge_role_defaults_to_alarmant_bridge`, `the_bridge_refuses_the_lane_role` |
| Bridge | The server address is `https://` | `an_insecure_base_is_refused`, `a_key_is_not_sent_over_plain_http_off_this_machine` (plain http to this machine is allowed) |
| Bridge | The account defaults to `ciresnave` | untested: the default is inline in the program's `run`, which only a started bridge reaches |
| Bridge | `ALARMANT_BRIDGE_SERVER_CERT_FILE` pins a self-signed certificate | untested for the bridge client; no hand check done |
| Keys | Read from the environment, never from arguments | `help_and_version_print_and_anything_else_is_refused_by_an_env_only_program` |
| Keys | Never printed | `token_never_prints`, `device_token_never_prints`, `debug_never_prints_the_key`, `errors_and_debug_never_carry_secrets_or_response_bodies`, `debug_never_shows_the_key` |
| Phone | Battery optimisation must be off; an unacknowledged self-test shows when the app stops waking | untested: needs a real phone left idle (Android only), not done |
| Licence | MIT OR Apache-2.0 | `LICENSE-MIT`, `LICENSE-APACHE` |
| Alert | Escalation steps at N, 2N, 3N (unresolved); `ALARMANT_MINUTES` 1 to 120, default 5 | `timer_escalates_to_second_app_then_pc_and_an_ack_ends_it`; read at `src/escalate.rs:156-170` (`tick` restarts the timer at now+N), `src/lib.rs:157` (the third ends Unresolved), `src/wire.rs:24` (`MAX_MINUTES`); `full_chain_on_a_fixed_timer` checks nothing fires before 2N or 3N (no hand break run) |
| Enrolment | The self-signed certificate is valid 1975-01-01 to 4096-01-01 | UNTESTED: read from the `rcgen` 0.14.12 source (`src/certificate.rs:84-85`) behind `generate_simple_self_signed` (`src/tls.rs:172`), not from a certificate this repository made |
| Alert | The daily self-test is not counted against the per-key alert limits | UNTESTED: read in `src/serve.rs:170-179` (the limiter is held by the `POST /alert` route) and `src/selftest.rs:107` (the self-test calls `raise_authorised`) |
| Watchdog | 60 s beats; 3 misses page, 3 good clear; 30 min quiet after an ack; 2 pages an hour | `two_missed_beats_page_nothing_and_the_third_pages_once` (3), `at_most_two_pages_an_hour_and_the_hold_is_audited_once` (2); 60 s and 30 min: `beats_are_60_seconds_and_the_quiet_time_30_minutes` |
| Alert | `POST /alert` body: both fields required strings, title not blank and at most 100 characters, body at most 1000; 400 for a bad body, 409 with no enrolled phone | `bad_bodies_are_400`, `no_registered_device_is_409`; limits at `src/raise.rs:16-18,89-96` |
| Alert | `POST /alert` needs no `Content-Type` header | UNTESTED: read in `src/serve.rs:178-215` (only `Authorization` is read from the request; `CONTENT_TYPE` appears in that file only on a response at `:273`); the tests do not send the call without the header |
| Watchdog | A heartbeat body is exactly the three keys `synapse` (`up`/`down`), `canary` (`ok`/`late`), `bridge` (`up`), sent as `Authorization: Bearer <heartbeat key>`; a bad beat is `down` or `late`; any other body is a 400 and not a beat | `parse_heartbeat` cases at `src/watchdog.rs:339-357`; Bearer read at `src/heartbeat.rs:54`, the 400 for an unparsable body at `:62-63`; the 400: `anything_but_the_fixed_shape_is_400_and_feeds_nothing` |
| Alert | `ALARMANT_SELFTEST_AT` is two-digit 24-hour `HH:MM`; deadline 1 to 1439 minutes; setting both TLS files and the self-signed names is refused at start | read at `src/selftest.rs:300-317` and `src/main.rs:228-231`; time and deadline: `the_schedule_settings_are_parsed_strictly`; the TLS-files-with-names refusal is UNTESTED |
| Alert | 503, 410 and 502 from `POST /alert` mean push service busy (retry), phone token gone (enrol again), push refused (do not retry) | read at `src/raise.rs:40-52,166-171`; the three statuses: `a_push_failure_answers_503_410_or_502_and_leaves_no_record` |
| Keys | A key is 32 or more characters (not bytes), ends trimmed, no other character check; the heartbeat key goes through the same check | `a_key_is_judged_by_character_count_and_not_by_content` (`src/routes.rs`), `src/main.rs:41-43,162-165`; the serve refusal itself is UNTESTED here |
| Self-test | A passed self-test writes no log line; only `alarmant: self-test failed` and `could not be raised` are written | read at `src/selftest.rs:195,198` (the only self-test lines in `selftest.rs`, `serve.rs`, `main.rs` by `grep eprintln`); `a_passed_self_test_writes_no_line_to_standard_error` (child process, standard error read; red when `notify_failures` treats every verdict as a failure) |
| Watchdog | `alarmant-bridge` posts the heartbeats when `ALARMANT_HEARTBEAT_KEY` is set in its environment | `the_heartbeat_is_on_only_when_its_key_is_set` and `a_set_key_with_a_bad_server_address_or_certificate_file_stops_the_bridge` (`src/bin/alarmant-bridge.rs`, the decision in `heartbeat_client`; red when a blank key turns the watchdog on); the post itself is `the_client_and_the_route_agree_end_to_end` (`src/canary.rs`); the 60-second cadence in `watch` and a live bridge are UNTESTED here |
| Alert | With no second phone enrolled the second push is skipped and the chain continues | `no_second_contact_means_no_push_and_no_second_token` (`src/second.rs:216`); the log line is `src/main.rs:257`, UNTESTED as text; that the PC step still follows at 2N is read from `src/escalate.rs`, not run for this case |
| Pieces | `ALARMANT_PC_SERVER` need not equal `ALARMANT_PUBLIC_URL`, but its host must be a name in the certificate | `the_pc_server_host_must_be_one_the_certificate_names` (`src/pcclient.rs`: `localhost` works, `127.0.0.1` refused, same server and certificate); `ALARMANT_PUBLIC_URL` is read only in `src/main.rs:81` |
| App | Enrolment does not depend on the permission checklist | read at `android/app/src/main/kotlin/com/thinkersjournal/alarmant/SetupActivity.kt:51-70` (the Register button shows while unregistered, whatever the items say); UNTESTED here, emulator tests are CI-only |
| Pieces | `alarmant-pc` takes no arguments | read at `src/bin/alarmant-pc.rs:19-30` (`USAGE`, `env_only`); UNTESTED as a README claim |
| Watchdog | The pause audit is the line `alarmant: watchdog paused for N min` on standard error | `an_accepted_pause_is_audited_by_the_served_binary` (read at `src/watchstate.rs:71`) |
| Enrolment | An enrolment code is valid 10 minutes and one-time | read at `src/enroll.rs:16` (`ENROLL_TTL_SECS` 600) and its module doc; ten minutes: `a_code_lasts_ten_minutes`, one-time: `a_reused_code_is_refused` |
| Self-test | The deadline is checked on the record, independent of the escalation chain | read at `src/selftest.rs:70-80` (`now - sent_at >= deadline_secs`); UNTESTED as a README claim |
| PC | The PC alarm polls, sounds a siren until Stop (which acknowledges), and cannot wake a PC | read in the header of `src/bin/alarmant-pc.rs`; Windows-only, not run here: UNTESTED |
| Phone | The setup screen lists six steps with OK or MISSING | read at `SetupActivity.kt:52-105`; no Kotlin test names it: UNTESTED |
| Self-test | It is raised to the first contact's phone only and starts no escalation timer | `a_self_test_pushes_the_first_phone_once_and_starts_no_timer`, `a_missed_self_test_is_only_noted_and_never_escalates`; hand breaks 2026-12-26 (a second push in `src/selftest.rs`; an escalation timer registered in `selftest_loop`): each turns the first test red by name |
| Keys | The admin key file's first line, trimmed, at least 32 characters; the admin client speaks plain `http://` to a loopback address | read at `src/adminapi.rs:52-55` and `:149`; `api_key_from_value` (`src/routes.rs:55`) trims; UNTESTED as README claims |
| Alert | The first refusal in an hour over the rate limit raises a throttle notice that escalates; the refused alert is not sent | read at `src/serve.rs:208-231` and `src/ratelimit.rs` (`notice_due`); UNTESTED as a README claim here |
| Install | Building needs Rust 1.98; the published crate is 0.5.4 | `CHANGELOG.md` 0.6.0 entry; crates.io read 2026-12-27; no build on the stated floor was run: UNTESTED |

Two claims were wrong and are corrected in `README.md`: the crate is published well past 0.0.0, and its list of what the repository holds was out of date.

## Hand breaks on the paging path

Each line was broken by hand, one at a time, and the named test run (2026-12-25, `80b9011`; unbroken: 275 library tests and the heartbeat key test passed). The first is the control.

| Break | Named test | Result |
|---|---|---|
| The escalation timer never fires (`src/escalate.rs`) | `full_chain_on_a_fixed_timer` | red |
| Silence never pages (`src/watchdog.rs`) | `two_missed_beats_page_nothing_and_the_third_pages_once` | red |
| Raising starts no timer (`src/wire.rs`) | `raise_starts_the_timer_and_unacked_alert_escalates` | red |
| Acknowledge leaves the timer running (`src/wire.rs`) | `ack_cancels_the_timer_and_nothing_is_sent` | red |
| Acknowledge is not recorded (`src/ack.rs`) | `first_ack_moves_sent_to_acked_and_records_the_time` | red |
| Any token acknowledges (`src/ack.rs`) | `wrong_missing_or_malformed_token_is_401_and_changes_nothing` | red |
| The PC's Acknowledge leaves the timer running (`src/serve.rs`) | `the_pc_key_acks_only_an_alert_at_the_pc_step` | red |
| FCM priority is not HIGH (`src/fcm.rs`) | `body_is_a_high_priority_data_message_without_a_notification_block` | red |
| FCM data carries an empty alert id (`src/fcm.rs`) | `data_carries_exactly_the_three_fields_the_app_reads` | survived (the test checked field names only); the test now asserts the id's value, and this break turns it red (rerun 2026-12-25) |
| No retry after a 401 (`src/push.rs`) | `a_401_clears_the_token_and_retries_once` | red |
| The heartbeat key may equal another (`src/main.rs`) | `serve_refuses_a_heartbeat_key_that_equals_another_key` | red |

The Android alarm code was not broken by hand: its tests need an emulator, which runs in CI.
