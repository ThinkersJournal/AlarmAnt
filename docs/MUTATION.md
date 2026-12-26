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

## `src/selftest.rs`, the two `LogNotifier` misses (2026-12-26)

At `18172a1`, the two mutants that no library test caught in the runs above (`LogNotifier::verdict_failed` and `raise_failed` replaced by `()`), after adding `log_notifier_lines_reach_standard_error`: 2 listed, 2 caught, 0 missed, 0 unviable, 0 timeouts; the unmutated baseline passed (193 s build, 9 s test). The test runs itself again as a child process with the output capture off and reads the child's real standard error for the two exact lines, so no production code changed. Control: the same two mutants were missed before the test existed (list above).
