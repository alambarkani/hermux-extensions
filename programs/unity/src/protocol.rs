//! Messages of the Language Server Protocol, each with its length in front.

use std::io::{self, BufRead, Write};

use serde::Deserialize;
use serde_json::{Value, json};

const METHOD_NOT_FOUND: i32 = -32601;

/// A request or, without an id, a notification.
#[derive(Debug, Deserialize)]
pub struct Message {
    pub id: Option<Value>,
    /// Empty for answers, which this server never waits for.
    #[serde(default)]
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

/// Returns nothing at the end of the input.
pub fn read(input: &mut impl BufRead) -> io::Result<Option<Message>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("Content-Length")
        {
            length = value.trim().parse().ok();
        }
    }
    let length: usize = length.ok_or_else(|| io::Error::other("A message has no length."))?;
    let mut content = vec![0; length];
    input.read_exact(&mut content)?;
    Ok(Some(serde_json::from_slice(&content)?))
}

pub fn write(output: &mut impl Write, message: &Value) -> io::Result<()> {
    let content = message.to_string();
    write!(output, "Content-Length: {}\r\n\r\n{content}", content.len())?;
    output.flush()
}

pub fn answer(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

pub fn refusal(id: &Value, method: &str) -> Value {
    let error = json!({ "code": METHOD_NOT_FOUND, "message": format!("{method} is not supported.") });
    json!({ "jsonrpc": "2.0", "id": id, "error": error })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_read_until_the_input_ends() {
        let mut stream = Vec::new();
        write(&mut stream, &json!({ "id": 1, "method": "ä", "params": {} })).unwrap();
        write(&mut stream, &json!({ "method": "b" })).unwrap();
        let mut input = stream.as_slice();
        let first = read(&mut input).unwrap().unwrap();
        assert_eq!((first.id, first.method.as_str()), (Some(json!(1)), "ä"));
        let second = read(&mut input).unwrap().unwrap();
        assert_eq!((second.id, second.method.as_str()), (None, "b"));
        assert!(read(&mut input).unwrap().is_none());
    }
}
