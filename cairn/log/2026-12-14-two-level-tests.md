---
cairn: log
change: two-level-tests
landed: 2026-12-14
---

# Tests on two levels: the rulings applied

The inventory of cairn/changes/two-level-tests met the owner's rulings of 2026-12-14 (io-free cairn/changes/family-two-level-tests). Ruling 10 answers Q1: the three hand-driven tests of tests/process.rs stay there, on the one `host` driver. No test moved and no code changed.

Left for the owner, the change staying `active`: Q2 (tests/readme.rs, a family-wide question) and Q3 (the two D rows, a_program_failing_reaches_the_coroutine_with_its_code and a_program_unable_to_start_says_why, deleted only once the reading that their behaviour is the host's is confirmed; io-process-std's tests cover both on real programs).

Counts per binary, before and after: lib 0, process 5, readme 1.
