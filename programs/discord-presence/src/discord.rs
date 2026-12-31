//! The connection to the Discord application on this computer.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};

use serde_json::{Value, json};

/// Tests set another name while compiling, to not talk to the real Discord.
const PIPE_PREFIX: &str = match option_env!("DISCORD_PIPE_PREFIX") {
    Some(prefix) => prefix,
    None => r"\\.\pipe\discord-ipc-",
};
/// Several Discord applications can run at once, each with a pipe of its own.
const MAX_PIPES: usize = 10;
const MAX_MESSAGE_BYTES: u32 = 1024 * 1024;

const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;

#[derive(Debug)]
pub enum Failure {
    /// Discord is not running or was closed, so trying again later can help.
    Unreachable,
    Refused(String),
}

impl From<io::Error> for Failure {
    fn from(_: io::Error) -> Self {
        Self::Unreachable
    }
}

pub fn open_pipe() -> Result<File, Failure> {
    (0..MAX_PIPES)
        .find_map(|index| OpenOptions::new().read(true).write(true).open(format!("{PIPE_PREFIX}{index}")).ok())
        .ok_or(Failure::Unreachable)
}

/// Every message waits for its answer. Windows would otherwise block writing while something
/// else reads from the same pipe.
pub struct Connection<S> {
    stream: S,
    last_nonce: u64,
}

impl<S: Read + Write> Connection<S> {
    pub fn open(stream: S, application_id: &str) -> Result<Self, Failure> {
        let mut connection = Self { stream, last_nonce: 0 };
        connection.send(HANDSHAKE, &json!({"v": 1, "client_id": application_id}))?;
        connection.receive()?;
        Ok(connection)
    }

    pub fn set_activity(&mut self, activity: &Value) -> Result<(), Failure> {
        self.last_nonce += 1;
        let nonce = self.last_nonce.to_string();
        let arguments = json!({"pid": std::process::id(), "activity": activity});
        self.send(FRAME, &json!({"cmd": "SET_ACTIVITY", "args": arguments, "nonce": nonce}))?;
        loop {
            let answer = self.receive()?;
            if answer["nonce"] != nonce.as_str() {
                continue;
            }
            if answer["evt"] == "ERROR" {
                return Err(Failure::Refused(message_of(&answer["data"])));
            }
            return Ok(());
        }
    }

    fn send(&mut self, kind: u32, content: &Value) -> Result<(), Failure> {
        let content = content.to_string();
        let mut message = Vec::with_capacity(content.len() + 8);
        message.extend(kind.to_le_bytes());
        message.extend((content.len() as u32).to_le_bytes());
        message.extend(content.as_bytes());
        self.stream.write_all(&message)?;
        Ok(self.stream.flush()?)
    }

    fn receive(&mut self) -> Result<Value, Failure> {
        loop {
            let (kind, length) = (self.read_number()?, self.read_number()?);
            if length > MAX_MESSAGE_BYTES {
                return Err(Failure::Unreachable);
            }
            let mut content = vec![0; length as usize];
            self.stream.read_exact(&mut content)?;
            let content: Value = serde_json::from_slice(&content).map_err(|_| Failure::Unreachable)?;
            match kind {
                PING => self.send(PONG, &content)?,
                CLOSE => return Err(close_reason(&content)),
                _ => return Ok(content),
            }
        }
    }

    fn read_number(&mut self) -> Result<u32, Failure> {
        let mut bytes = [0; 4];
        self.stream.read_exact(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }
}

/// Discord also closes connections when it quits or is asked too often.
fn close_reason(content: &Value) -> Failure {
    const INVALID_APPLICATION_ID: i64 = 4000;
    match content["code"].as_i64() {
        Some(INVALID_APPLICATION_ID) => Failure::Refused(message_of(content)),
        _ => Failure::Unreachable,
    }
}

fn message_of(content: &Value) -> String {
    content["message"].as_str().unwrap_or("no reason given").to_owned()
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    /// Discord with prepared answers.
    struct FakeDiscord {
        answers: Cursor<Vec<u8>>,
        received: Vec<u8>,
    }

    impl FakeDiscord {
        fn new(answers: &[(u32, Value)]) -> Self {
            let mut bytes = Vec::new();
            for (kind, content) in answers {
                let content = content.to_string();
                bytes.extend(kind.to_le_bytes());
                bytes.extend((content.len() as u32).to_le_bytes());
                bytes.extend(content.as_bytes());
            }
            Self { answers: Cursor::new(bytes), received: Vec::new() }
        }
    }

    impl Read for FakeDiscord {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.answers.read(buffer)
        }
    }

    impl Write for FakeDiscord {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.received.write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn an_activity_is_sent_after_the_handshake_and_pings_are_answered() {
        let discord = FakeDiscord::new(&[
            (FRAME, json!({"cmd": "DISPATCH", "evt": "READY"})),
            (PING, json!({"beat": 7})),
            (FRAME, json!({"cmd": "SET_ACTIVITY", "evt": null, "nonce": "1"})),
        ]);
        let mut connection = Connection::open(discord, "42").unwrap();
        connection.set_activity(&json!({"details": "Editing ä.rs"})).unwrap();
        let received = String::from_utf8_lossy(&connection.stream.received).into_owned();
        for expected in [r#""client_id":"42""#, r#""details":"Editing ä.rs""#, r#"{"beat":7}"#] {
            assert!(received.contains(expected), "{expected}");
        }
    }

    #[test]
    fn only_reasons_that_stay_are_refusals() {
        let open = |answers: &[(u32, Value)]| Connection::open(FakeDiscord::new(answers), "1").err();
        let invalid = open(&[(CLOSE, json!({"code": 4000, "message": "Invalid Client ID"}))]);
        assert!(matches!(invalid, Some(Failure::Refused(reason)) if reason == "Invalid Client ID"));
        assert!(matches!(open(&[(CLOSE, json!({"code": 1000}))]), Some(Failure::Unreachable)));
        assert!(matches!(open(&[]), Some(Failure::Unreachable)));
    }
}
