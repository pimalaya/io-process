---
cairn: change
id: two-level-tests
status: active
created: 2026-12-14
---

# Tests on two levels (GUIDELINES tests-002)

## Why

GUIDELINES tests-002 and the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests) leave a crate two levels of tests: unit tests in src/, no network, a coroutine driven by hand; integration tests in tests/, production code through the public interface against real implementations. This proposal is the inventory; it changes no code.

io-process holds one request only: no host, no I/O. Its integration level lives in io-process-std, whose tests run real programs. The tests of tests/process.rs drive a `Pump` by hand, each yield answered in process by a canned shell (`host`, `run`): hand drivers, not fakes. Their place is the family's open question Q6.

## Summary

Pure unit tests in src/: 0.

Classified: 6 tests, all in tests/.

| Category | Count | Where |
| --- | --- | --- |
| D, duplicate | 2 | process.rs 2 |
| U, unit | 1 | readme.rs 1 |
| H, hand driver in tests/ | 3 | process.rs 3 |
| F, C, O, P, G | 0 | |
| I, integration | 0 | |
| K, keep otherwise | 0 | |

Per test binary today (test attributes counted, no build): lib 0, process 5, readme 1. After, Q6 answered "stay": lib 1, process 3, readme gone. Q6 answered "move": lib 4, the process and readme binaries gone.

## Tables

### tests/process.rs

The driver is `host` (lines 82-103) with the canned shell `run` and `command` (lines 43-70): 61 lines, a `Pump` over `Shell` resumed by the test.

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| the_command_reaches_the_host_and_its_output_the_coroutine | H | The command reaches `host` whole, the output comes up whole. | Q6 |
| a_program_failing_reaches_the_coroutine_with_its_code | D | io-process decides nothing on a status: the reply passes up as the test above shows, whatever its fields. The behaviour is io-process-std's, pinned on a real program by a_program_reads_its_input_and_reports_its_output (exit 3). | delete |
| a_program_unable_to_start_says_why | D | Same: the "no code, reason on stderr" convention is the host's, pinned by io-process-std's a_program_failing_to_start_says_why. | delete |
| the_request_forwards_through_a_layer | H | The `counter` layer (lines 133-156) forwarding by `ProcessExec::forward`, under `host`. | Q6 |
| the_vocabulary_forwards_the_request | H | The vocabulary's own `forward`, an inline relay under `host`. | Q6 |

### tests/readme.rs

| Test | Cat. | Reason | Target |
| --- | --- | --- | --- |
| readme_shows_the_hello_example | U | A text check of README.md against examples/hello.rs, no I/O. | src/lib.rs test module; family question Q2 |

## Test-only code

Production code: none. No `#[cfg(test)]` item, no test-only constructor or constant in src/lib.rs.

Fakes in tests/: none. `run` is the canned reply of the hand driver `host`, not a module in a catalogue nor a peer on a socket.

## Integration gaps

None in this crate: it holds no I/O. Real programs are io-process-std's tests/process.rs.

## Questions for the owner

- Q1 (family Q6): the 3 H tests stay in tests/process.rs, or move to the test module of src/lib.rs with `host` and `run` copied there.
- Q2 (family-wide, the 12 io-free crates): tests/readme.rs becomes a unit test closing src/lib.rs, or is deleted as a lint rather than a test.
- Q3: the two D rows delete tests that only pass a canned reply up, on the reading that their behaviour belongs to the host; confirm.
