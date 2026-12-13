#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # io-process
//!
//! The process request of [io-free] coroutines: a program run to its end
//! by the host ([`ProcessExec`]), so a coroutine spawns nothing of its own
//! and stays `no_std`. The request only: a host performs it
//! (io-process-std, say), a layer may answer it as a coroutine (canned
//! outputs in a test).
//!
//! The request routes to the slot [`ProcessSlot`]. A coroutine asks it
//! through [`ProcessAsk`] on its [`Io`] token, bound by
//! [`Yields<ProcessExec>`].
//!
//! ## A program, to its end
//!
//! A [`ProcessCommand`] names the program then its arguments, and what it
//! reads on its standard input. The host runs it to its end and replies
//! with a [`ProcessOutput`]: its exit code, what it wrote on its standard
//! output and on its standard error.
//!
//! The reply is no `Result`: a program that could not start ends with no
//! exit code, the reason on its standard error, and the coroutine judges
//! the output as it judges a program's failure.
//!
//! ## Hosts
//!
//! A host matches the request, alone or in a vocabulary, and answers with
//! [`Answer::reply`].
//!
//! ## Layers
//!
//! The request passes one level down ([`Forward`]), its reply going up as
//! is.
//!
//! [io-free]: https://docs.rs/io-free
//! [`Answer::reply`]: io_free::pump::Answer::reply
//! [`Forward`]: io_free::forward::Forward
//! [`Io`]: io_free::io::Io
//! [`Yields<ProcessExec>`]: io_free::vocab::Yields

extern crate alloc;

use core::future::Future;

use alloc::{string::String, vec::Vec};

use io_free::{
    buffer::HostBuffers,
    driver::Yielding,
    forward::{Forward, owned},
    io::{AsIs, Io},
    pump::Answer,
    slot::Route,
    vocab::{Request, Vocab, Yields},
};

/// The slot of the process request: the host's programs.
pub enum ProcessSlot {}

/// A program to run.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProcessCommand {
    /// The program then its arguments.
    pub argv: Vec<String>,
    /// What the program reads on its standard input.
    pub stdin: Vec<u8>,
}

/// How a program ended.
#[derive(Clone, Debug, Default)]
pub struct ProcessOutput {
    /// The exit code, `None` when a signal ended it or it could not start.
    pub status: Option<i32>,
    /// What the program wrote on its standard output.
    pub stdout: Vec<u8>,
    /// What it wrote on its standard error, or why it could not start.
    pub stderr: Vec<u8>,
}

/// Runs a program to its end.
pub enum ProcessExec {}

impl Request for ProcessExec {
    type Params = ProcessCommand;
    type Output<'a> = ProcessOutput;
}

/// The process request goes to [`ProcessSlot`].
impl Route for ProcessExec {
    type Slot = ProcessSlot;
}

/// The reply owns its data: it goes up as is.
impl Forward for ProcessExec {
    fn forward<V, W, B>(
        io: Io<V>,
        ask: ProcessCommand,
        answer: Answer<'_, W, B>,
    ) -> impl Future<Output = ()>
    where
        V: Yields<Self>,
        W: Yields<Self>,
        B: HostBuffers,
    {
        owned::<Self, _, _, _, _>(io, ask, answer)
    }
}

/// The process request, asked through the [`Io`] token.
///
/// Implemented for every `Io`: bring it in scope
/// (`use io_process::ProcessAsk`) and ask `io.exec(...)`, which holds when
/// the vocabulary yields [`ProcessExec`].
pub trait ProcessAsk: Copy {
    /// The vocabulary the token asks over.
    type Vocab: Vocab;

    /// Runs a program to its end.
    fn exec(
        self,
        command: ProcessCommand,
    ) -> Yielding<Self::Vocab, ProcessExec, AsIs<ProcessOutput>>
    where
        Self::Vocab: Yields<ProcessExec>;
}

impl<V: Vocab> ProcessAsk for Io<V> {
    type Vocab = V;

    fn exec(self, command: ProcessCommand) -> Yielding<V, ProcessExec, AsIs<ProcessOutput>>
    where
        V: Yields<ProcessExec>,
    {
        Yielding::new(command, |output| output)
    }
}
