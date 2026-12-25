# Mutation testing

## `src/ack.rs` and `src/push.rs` (2026-12-25)

cargo-mutants 27.1.0 at `e42bc3e`, one job, library tests only (`--cargo-test-arg=--lib`, so the integration tests did not run). Later commits: documentation only. Before the run, removing the line that records an Acknowledge turned `first_ack_moves_sent_to_acked_and_records_the_time` red; the unmutated baseline then passed.

| Listed | Caught | Missed | Unviable | Timeouts |
|---|---|---|---|---|
| 100 | 65 | 10 | 25 | 0 |

The 10 missed, with what each means (read from the code; no test has been added for them yet):

| Mutant | What no library test notices |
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
