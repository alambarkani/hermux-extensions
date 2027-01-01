use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::completion::suggestions;
use crate::documents::{Documents, Position};
use crate::hover::explanation;
use crate::protocol::{Message, answer, refusal};

/// The client sends the whole text after every change.
const SYNC_FULL: u32 = 1;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Opened {
    text_document: TextDocument,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Changed {
    text_document: TextDocument,
    content_changes: Vec<Content>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Place {
    text_document: TextDocument,
    position: Position,
}

#[derive(Deserialize)]
struct TextDocument {
    uri: String,
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct Content {
    text: String,
}

#[derive(Default)]
pub struct Server {
    documents: Documents,
}

impl Server {
    /// Returns the answer to a request.
    pub fn handle(&mut self, message: Message) -> Option<Value> {
        let Some(id) = message.id else {
            self.receive(&message.method, message.params);
            return None;
        };
        if message.method.is_empty() {
            return None;
        }
        let result = match message.method.as_str() {
            "initialize" => capabilities(),
            "shutdown" => Value::Null,
            "textDocument/completion" => json!(self.at(message.params, suggestions).unwrap_or_default()),
            "textDocument/hover" => match self.at(message.params, explanation).flatten() {
                Some(text) => json!({ "contents": { "kind": "markdown", "value": text } }),
                None => Value::Null,
            },
            method => return Some(refusal(&id, method)),
        };
        Some(answer(&id, result))
    }

    fn receive(&mut self, method: &str, params: Value) {
        match method {
            "textDocument/didOpen" => {
                if let Some(Opened { text_document }) = read(params) {
                    self.documents.open(&text_document.uri, &text_document.text);
                }
            }
            "textDocument/didChange" => {
                if let Some(Changed { text_document, content_changes }) = read(params)
                    && let Some(content) = content_changes.last()
                {
                    self.documents.change(&text_document.uri, &content.text);
                }
            }
            "textDocument/didClose" => {
                if let Some(Opened { text_document }) = read(params) {
                    self.documents.close(&text_document.uri);
                }
            }
            _ => {}
        }
    }

    fn at<T>(&self, params: Value, look: fn(&str, usize) -> T) -> Option<T> {
        let Place { text_document, position } = read(params)?;
        let (text, offset) = self.documents.find(&text_document.uri, position)?;
        Some(look(text, offset))
    }
}

fn capabilities() -> Value {
    json!({
        "capabilities": {
            "textDocumentSync": { "openClose": true, "change": SYNC_FULL },
            "completionProvider": {},
            "hoverProvider": true,
        },
        "serverInfo": { "name": env!("CARGO_PKG_NAME"), "version": env!("CARGO_PKG_VERSION") },
    })
}

fn read<T: DeserializeOwned>(params: Value) -> Option<T> {
    serde_json::from_value(params).ok()
}
