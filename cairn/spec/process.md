---
cairn: spec
capability: process
status: current
---

# Processes

The process request of io-process, how a coroutine asks it, what it replies and how it passes through a layer. A host performs it (io-process-std), a layer may answer it as a coroutine; io-free knows none of it.

### Requirement: The request lives at the crate root

`ProcessExec`, its command `ProcessCommand`, its reply `ProcessOutput` and `ProcessSlot` SHALL live at the crate root. A coroutine SHALL ask it through `ProcessAsk::exec`, implemented for every `io_free::io::Io`, bound by `io_free::vocab::Yields<ProcessExec>`. The request SHALL route to `ProcessSlot`. No module SHALL re-export another's items.

#### Scenario: A program run by a library
- GIVEN a library coroutine running a password command
- WHEN it imports the request
- THEN it names `io_process::ProcessExec`, and `exec` comes with `io_process::ProcessAsk` in scope

### Requirement: A program runs to its end on the host

`ProcessExec` SHALL ask the host to run one program to its end, naming the program then its arguments (`ProcessCommand::argv`) and what it reads on its standard input (`ProcessCommand::stdin`). The host SHALL reply with a `ProcessOutput`: the exit code, `None` when a signal ended the program or it could not start, what it wrote on its standard output, and on its standard error or why it could not start. The reply SHALL NOT be a `Result`: the coroutine judges a program that could not start as it judges any program's failure.

#### Scenario: A program missing
- GIVEN a host where the program asked does not exist
- WHEN a coroutine runs it
- THEN it gets no exit code and the reason on the standard error, and goes on

#### Scenario: A program failing
- GIVEN a program exiting with code 1
- WHEN a coroutine runs it
- THEN it gets `Some(1)` and what the program wrote

### Requirement: The request forwards

`ProcessExec` SHALL implement `io_free::forward::Forward`, its reply going up as is.

#### Scenario: A layer over a coroutine running programs
- GIVEN a layer answering requests of its own and forwarding `ProcessExec` below
- WHEN its inner coroutine runs a program, then one that cannot start
- THEN both commands reach the host below whole, and both outputs the inner coroutine as the host gave them
