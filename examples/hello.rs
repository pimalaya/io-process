//! # Hello
//!
//! A coroutine running `tr` to shout a greeting, run on an application
//! whose process module answers from canned outputs. README.md shows this
//! file as is.

use io_free::{app, io::Io, run::Run, vocab::Yields};
use io_process::{ProcessAsk, ProcessCommand, ProcessExec};

/// The protocol: no process, no runtime, only requests.
async fn shout<V: Yields<ProcessExec>>(io: Io<V>, words: &str) -> Result<String, String> {
    let command = ProcessCommand {
        argv: ["tr", "a-z", "A-Z"].map(String::from).to_vec(),
        stdin: words.as_bytes().to_vec(),
    };

    let output = io.exec(command).await;

    match output.status {
        Some(0) => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
        _ => Err(String::from_utf8_lossy(&output.stderr).into_owned()),
    }
}

/// The process module: canned outputs here, `std::process::Command`
/// (io-process-std) elsewhere.
mod canned {
    use io_free::{
        app::{self, Serve},
        buffer::HostBuffers,
        pump::Answer,
        vocab::Yields,
    };
    use io_process::{ProcessCommand, ProcessExec, ProcessOutput, ProcessSlot};

    pub struct Canned;

    impl app::Module<'_> for Canned {
        type Vocab = ProcessExec;
        type View = ();

        fn new((): ()) -> Self {
            Self
        }
    }

    impl<V: Yields<ProcessExec>> Serve<ProcessExec, V> for Canned {
        fn serve<B: HostBuffers>(&mut self, ask: ProcessCommand, answer: Answer<'_, V, B>) {
            println!("> {}", ask.argv.join(" "));

            let output = match ask.argv.first().map(String::as_str) {
                Some("tr") => ProcessOutput {
                    status: Some(0),
                    stdout: ask.stdin.to_ascii_uppercase(),
                    stderr: Vec::new(),
                },
                _ => ProcessOutput {
                    status: None,
                    stdout: Vec::new(),
                    stderr: b"program not found".to_vec(),
                },
            };

            answer.reply(V::reply(output));
        }
    }

    pub type Module<'a> = Canned;
    pub type Slot = ProcessSlot;
}

app! {
    process: canned;
}

fn main() {
    let mut app = App::new(&());
    let shouted = app.run(|io| shout(io, "hello"));
    println!("< {}", shouted.unwrap());
}
