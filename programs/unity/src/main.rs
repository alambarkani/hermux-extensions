//! A language server for the messages that Unity sends to scripts, such as `Update`. The compiler
//! knows nothing about them, so neither do language servers for C#.

mod code_outline;
mod completion;
mod declaration;
mod documents;
mod hover;
mod messages;
mod protocol;
mod server;
mod unity_project;

use std::io::{BufReader, stdin, stdout};
use std::process::ExitCode;

use server::Server;

fn main() -> ExitCode {
    let mut input = BufReader::new(stdin().lock());
    let mut output = stdout().lock();
    let mut server = Server::default();
    loop {
        let message = match protocol::read(&mut input) {
            Ok(Some(message)) => message,
            Ok(None) => return ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        };
        if message.method == "exit" {
            return ExitCode::SUCCESS;
        }
        if let Some(answer) = server.handle(message)
            && let Err(error) = protocol::write(&mut output, &answer)
        {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    }
}
