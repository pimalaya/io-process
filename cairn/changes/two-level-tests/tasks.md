---
cairn: tasks
change: two-level-tests
---

# Tasks

- [ ] Owner rulings on Q2 and Q3 of the proposal (Q1, the family's Q6, is ruling 10: the H tests stay in tests/).
- [ ] Delete a_program_failing_reaches_the_coroutine_with_its_code and a_program_unable_to_start_says_why as ruled in Q3.
- [ ] Move readme_shows_the_hello_example as ruled in Q2; delete tests/readme.rs.
- [x] The 3 H tests and `host` stay in tests/process.rs (ruling 10).
- [x] Gate: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings` (and default features), `cargo test` default and all features, `cargo deny check`, cairn/verify.sh; counts per binary before and after: lib 0, process 5, readme 1.
- [x] Log 2026-12-14-two-level-tests.md.
- [ ] Archive the change once Q2 and Q3 are ruled and carried out.
