# Mutation testing

## `src/ack.rs` and `src/push.rs` (2026-12-25)

cargo-mutants 27.1.0 at `e42bc3e`, one job, library tests only (`--cargo-test-arg=--lib`, so the integration tests did not run). Later commits: documentation only. Before the run, removing the line that records an Acknowledge turned `first_ack_moves_sent_to_acked_and_records_the_time` red; the unmutated baseline then passed.

| Listed | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|
| 100 | 65 | 10 | 25 | 0 |

The 10 missed in that run, with what no test noticed:

| Mutant | What no library test noticed |
|---|---|
| `src/ack.rs:39` `\|\|` to `&&` in `AckToken::from_digest_hex` | a stored digest of the wrong length or with non-hex characters not being refused |
| `src/ack.rs:80` `Debug` for `AckToken` prints nothing | the redacted text itself (tests check only that the token is absent) |
| `src/ack.rs:86` `Display` for `AckToken` prints nothing | the same |
| `src/ack.rs:156` `MemoryStore::is_empty` is always true | a non-empty store saying it is empty |
| `src/ack.rs:221` `set_second_ack_token` ignores the acknowledged state | a second token being set on an already acknowledged alert, at this level |
| `src/ack.rs:279` `\|` to `^` in `acknowledge` | a token matching both contacts' digests; with two different tokens the two forms agree |
| `src/push.rs:29` `*` to `+` in `MAX_BODY` | the limit on a response body shrinking from 64 KiB to 1088 bytes |
| `src/push.rs:52` `Debug` for `HttpPushTransport` prints nothing | the redacted text itself |
| `src/push.rs:60` `unix_now` returns 0 | the real clock (tests supply their own) |
| `src/push.rs:60` `unix_now` returns 1 | the same |

### Rerun after adding tests

At `76fe025` (later commits: documentation only), the same 10 mutants only, library tests only: 10 listed, 10 caught, 0 missed, 0 unviable, 0 timeouts. The unmutated baseline passed and clippy (all targets) was clean. Each was caught by one of the new tests:

- `a_stored_digest_of_the_wrong_length_is_refused` (`ack.rs:39`)
- `a_token_prints_only_its_redaction_mark` (`ack.rs:80`, `:86`)
- `a_store_with_a_record_is_not_empty` (`ack.rs:156`)
- `an_acknowledged_alert_takes_no_second_token` (`ack.rs:221`)
- `one_token_held_by_both_contacts_still_acknowledges` (`ack.rs:279`)
- `an_answer_of_a_few_kilobytes_is_read_whole` (`push.rs:29`)
- `the_transport_debug_names_itself_and_its_endpoint` (`push.rs:52`)
- `the_default_clock_is_the_real_one` (`push.rs:60`, both)

The other 90 mutants were not rerun.

## `src/selftest.rs` (2026-12-26)

cargo-mutants 27.1.0 at `8b499c2`, one job, library tests only (`--cargo-test-arg=--lib`). The unmutated baseline passed (172 s build, 14 s test).

| Listed | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|
| 77 | 64 | 5 | 8 | 0 |

64 + 5 + 8 = 77, the listed total. The 5 missed: `selftest.rs:161` `>` to `<` in `SelfTest::next_wake` (no test reached a new day with a reported test), `:194` and `:198` `LogNotifier::verdict_failed` and `raise_failed` replaced by `()`, `:214` and `:218` `+=` to `*=` in `notify_failures` (no test read the returned count).

### Rerun after adding tests

At `35d2180` (later commits: documentation and changelog only), only the mutants in `next_wake`, `notify_failures` and `LogNotifier`: 23 listed, 19 caught, 2 missed, 2 unviable, 0 timeouts (19 + 2 + 2 = 23); baseline passed (252 s build, 12 s test). New tests: `next_wake_is_now_once_tomorrows_slot_has_come` (with a control a minute before the slot) and `notify_failures_counts_what_it_sent` (with a control where a pass tells nobody).

Both `LogNotifier` mutants are caught on this branch by `log_notifier_lines_reach_standard_error`, which runs the test binary again as a child process and reads its standard error. The full rerun below is the total for this file.

### Full rerun with all the self-test tests (2026-12-26)

cargo-mutants 27.1.0 at `08c0768`, one job, library tests only, `--no-shuffle`. The unmutated baseline passed (170 s build, 9 s test).

| Listed | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|
| 77 | 70 | 0 | 7 | 0 |

70 + 0 + 7 = 77, the listed total, the same 77 as the first run at `8b499c2`. Control: that first run, with the same command, listed 5 missed (`:161`, `:194`, `:198`, `:214`, `:218`), so the command can report misses. The unviable count is 7 here and 8 there; the listing was not compared mutant by mutant.

### Red-first checks of the two README tests added with A21 (2026-12-26)

Each test is green unbroken, then red under a hand break that was restored afterwards (`git status` clean):

| Break | Named test | Result |
|---|---|---|
| `chars().count()` to `len()` in `api_key_from_value` (`src/routes.rs`) | `a_key_is_judged_by_character_count_and_not_by_content` | red at the 16-character assertion |
| `PcClient::trusting` no longer adds the server's certificate (`src/pcclient.rs`) | `the_pc_server_host_must_be_one_the_certificate_names` (and `a_self_signed_server_is_trusted_only_with_its_own_certificate`) | red at the control (the certificate's own name no longer answers) |

The hostname refusal itself is the TLS library's: `httpant-client` 0.10.10 has no switch to turn hostname checking off (its trust methods are `root_store` and `add_root_pem`), so a break that accepts `127.0.0.1` could not be built. The test pins the library's behaviour for the README sentence; a regression in the library's hostname check would show as its `127.0.0.1` assertion failing, which this check did not demonstrate.

## `src/lib.rs` (2026-12-27)

cargo-mutants 27.1.0 at `fe77949`, one job, library tests only (`--cargo-test-arg=--lib`), `--no-shuffle`. The unmutated baseline passed (244 s build, 9 s test).

| Listed | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|
| 8 | 5 | 0 | 3 | 0 |

5 + 0 + 3 = 8, the listed total (`cargo mutants --file src/lib.rs --list` printed 8 lines). The 3 unviable are `Alert::restore`, `Alert::stage` and `Alert::state` replaced by `Default::default()` (the types have no `Default`, so the mutant does not compile).

### Red-first check of the passed-self-test test (2026-12-27)

Break: `v.is_failure()` replaced by `true` in `notify_failures` (`src/selftest.rs`), at `5b73f03`. Named test: `a_passed_self_test_writes_no_line_to_standard_error`. Unbroken: passed (0.12 s). Broken: red, the child wrote `alarmant: self-test failed: Passed alert=abc` and `sent=1`. The break was made in a separate worktree and restored (`git status` clean) before the worktree was removed.

## `src/auth.rs` (2026-12-27)

cargo-mutants 27.1.0, one job, library tests only (`--cargo-test-arg=--lib`), `--no-shuffle`, over a clean tree.

| Run | Head | Listed | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|---|---|
| First | `36ebc21` | 34 | 28 | 2 | 4 | 0 |
| Rerun | `12d8f50` | 34 | 30 | 0 | 4 | 0 |

28 + 2 + 4 = 34 and 30 + 0 + 4 = 34, the listed total (`Found 34 mutants to test`). The 2 misses of the first run (the control: the same command can report misses) were `<impl fmt::Debug for AccessToken>::fmt` and `<impl fmt::Display for AccessToken>::fmt` replaced with `Ok(Default::default())`, because the test only checked that the secret was absent, which empty output also satisfies. `token_response_gives_a_redacted_token_with_an_expiry` now asserts the exact text of both. Unbroken it passes; with `Display::fmt` replaced it fails at `src/auth.rs:380` (left `""`, right `"<redacted>"`), and with `Debug::fmt` replaced it fails at `:372` (left `""`, right `"AccessToken(<redacted>, expires_at: 3699)"`); each break was restored and `git diff` showed only the added assertions. The unviable 4 were not compared mutant by mutant between the two runs.
