//! # Process request
//!
//! The command asked reaches the host whole and the program's output the
//! coroutine, a program that could not start reaches it as such, and the
//! request forwards through a layer.

use std::{
    future::Future,
    pin::{Pin, pin},
};

use io_free::{
    buffer::ReadBufferNone,
    forward::Forward,
    io::Io,
    pump::{Pump, PumpState},
    vocab,
    vocab::{Request, Yields},
};
use io_process::*;

/// Counts, a request of this test alone.
pub enum Count {}

impl Request for Count {
    type Params = ();
    type Output<'a> = usize;
}

vocab! {
    App, AppYield, AppOutput {
        Exec(ProcessExec),
        Count(Count),
    }
}

vocab! {
    Shell, ShellYield, ShellOutput {
        Exec(ProcessExec),
    }
}

/// The command running `argv` with `stdin`.
fn command(argv: &[&str], stdin: &[u8]) -> ProcessCommand {
    ProcessCommand {
        argv: argv.iter().map(|arg| String::from(*arg)).collect(),
        stdin: stdin.to_vec(),
    }
}

/// A shell knowing `cat`, which echoes its input, and `false`; any other
/// program cannot start.
fn run(command: &ProcessCommand) -> ProcessOutput {
    match command.argv.first().map(String::as_str) {
        Some("cat") => ProcessOutput {
            status: Some(0),
            stdout: command.stdin.clone(),
            stderr: Vec::new(),
        },
        Some("false") => ProcessOutput {
            status: Some(1),
            ..ProcessOutput::default()
        },
        _ => ProcessOutput {
            status: None,
            stdout: Vec::new(),
            stderr: b"No such file or directory".to_vec(),
        },
    }
}

/// Runs `command` through a vocabulary bound by the request only, keeping
/// what a test compares.
async fn exec<V: Yields<ProcessExec>>(
    io: Io<V>,
    command: ProcessCommand,
) -> (Option<i32>, Vec<u8>, Vec<u8>) {
    let output = io.exec(command).await;
    (output.status, output.stdout, output.stderr)
}

/// Runs `coroutine` over [`Shell`], answering from [`run`], and records
/// the commands asked.
fn host<F: Future>(coroutine: F) -> (F::Output, Vec<ProcessCommand>) {
    let coroutine = pin!(coroutine);
    let mut pump = Pump::<Shell, _, _>::new(coroutine, ReadBufferNone::default());
    let mut asked = Vec::new();

    let output = loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ShellYield::Exec(command),
                answer,
            } => {
                answer.reply(ShellOutput::Exec(run(&command)));
                asked.push(command);
            }
            PumpState::Complete(output) => break output,
        }
    };

    (output, asked)
}

#[test]
fn the_command_reaches_the_host_and_its_output_the_coroutine() {
    let cat = command(&["cat", "-"], b"hello");
    let (output, asked) = host(exec(Io::<Shell>::new(), cat.clone()));

    assert_eq!(output, (Some(0), b"hello".to_vec(), Vec::new()));
    assert_eq!(asked, [cat]);
}

#[test]
fn a_program_failing_reaches_the_coroutine_with_its_code() {
    let (output, _) = host(exec(Io::<Shell>::new(), command(&["false"], b"")));

    assert_eq!(output, (Some(1), Vec::new(), Vec::new()));
}

#[test]
fn a_program_unable_to_start_says_why() {
    let missing = command(&["nowhere"], b"");
    let (output, asked) = host(exec(Io::<Shell>::new(), missing.clone()));

    assert_eq!(
        output,
        (None, Vec::new(), b"No such file or directory".to_vec())
    );
    assert_eq!(asked, [missing]);
}

/// A layer over `App` answering the counts itself and passing the
/// programs down, `inner` pinned by the caller.
async fn counter<F: Future>(inner: Pin<&mut F>) -> F::Output {
    let mut pump = Pump::<App, _, _>::new(inner, ReadBufferNone::default());
    let mut count = 0;

    loop {
        match pump.resume() {
            PumpState::Yielded {
                request: ask,
                answer,
            } => match ask {
                AppYield::Exec(command) => {
                    ProcessExec::forward(Io::<Shell>::new(), command, answer).await
                }
                AppYield::Count(()) => {
                    count += 1;
                    answer.reply(AppOutput::Count(count));
                }
            },
            PumpState::Complete(output) => break output,
        }
    }
}

#[test]
fn the_request_forwards_through_a_layer() {
    let inner = async {
        let io = Io::<App>::new();
        let cat = exec(io, command(&["cat"], b"through")).await;
        let missing = exec(io, command(&["nowhere"], b"")).await;
        let count = io.r#yield::<Count, _, _>((), |count| count).await;
        (cat, missing, count)
    };

    let inner = pin!(inner);
    let ((cat, missing, count), asked) = host(counter(inner));

    assert_eq!(cat, (Some(0), b"through".to_vec(), Vec::new()));
    assert_eq!(missing.0, None);
    assert_eq!(count, 1);
    assert_eq!(asked.len(), 2);
}

/// The vocabulary's own `forward` passes the request down too.
#[test]
fn the_vocabulary_forwards_the_request() {
    let relay = async |inner: Pin<&mut _>| {
        let mut pump = Pump::<Shell, _, _>::new(inner, ReadBufferNone::default());

        loop {
            match pump.resume() {
                PumpState::Yielded {
                    request: ask,
                    answer,
                } => ask.forward(Io::<Shell>::new(), answer).await,
                PumpState::Complete(output) => break output,
            }
        }
    };

    let inner = pin!(exec(Io::<Shell>::new(), command(&["cat"], b"x")));
    let (output, asked) = host(relay(inner));

    assert_eq!(output, (Some(0), b"x".to_vec(), Vec::new()));
    assert_eq!(asked, [command(&["cat"], b"x")]);
}
