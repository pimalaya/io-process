---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free's process module (io-free 6888fc1, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`. This is the process domain. The repository held the io-socket era's io-process (0.0.2 on crates.io: a `Command` builder, spawn and pipeline coroutines, std and tokio runtimes), replaced whole on master; its history stays in git.

The request, its command and its output came over unchanged in behaviour. What changed is the shape around it:

- paths: `io_free::process::*` became `io_process::*`, everything at the crate root;
- the `Io` method `exec` became the extension trait `ProcessAsk`: io-free can no longer hold it as an inherent method;
- `io_free::slot::Process` became `ProcessSlot`.

`ProcessExec` stays without `Fallible`: its reply is no `Result`. io-free tested programs only within its machinery tests; the suite here is new: the request through `ProcessAsk`, a program failing, one unable to start, the request forwarded alone and through its vocabulary.

Capabilities recorded: process.
