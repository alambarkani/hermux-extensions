use std::io::BufRead;
use std::process;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use serde::Deserialize;

/// What HermuxCode sends, one line of JSON each.
#[derive(Debug, Deserialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum Message {
    Start { settings: Settings },
    Activity(WorkState),
    /// Later versions of HermuxCode may tell more.
    #[serde(other)]
    Unknown,
}

/// The settings in the manifest of the extension.
#[derive(Clone, Debug, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub application_id: String,
    /// Shown instead of the name of the Discord application, unless empty.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub logo: Logo,
    #[serde(default = "enabled")]
    pub show_file: bool,
    #[serde(default = "enabled")]
    pub show_folder: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Logo {
    #[default]
    Hermuxcode,
    FileType,
}

fn enabled() -> bool {
    true
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct WorkState {
    pub folder: Option<String>,
    pub file: Option<String>,
    pub language: Option<String>,
}

/// Reads messages on a thread of its own. The end of the input means that HermuxCode was closed,
/// which ends this program even while it waits for Discord. Discord then clears the presence.
pub fn listen() -> Receiver<Message> {
    let (sender, receiver) = channel();
    thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            match serde_json::from_str(&line) {
                Ok(message) => {
                    let _ = sender.send(message);
                }
                Err(error) => {
                    eprintln!("HermuxCode sent something unexpected: {error}");
                    process::exit(1);
                }
            }
        }
        process::exit(0);
    });
    receiver
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_of_the_editor_are_understood() {
        let start = r#"{"event":"start","editorVersion":"0.4.0","settings":{"application_id":"1","show_file":false}}"#;
        let Message::Start { settings } = serde_json::from_str(start).unwrap() else { panic!() };
        assert_eq!((settings.application_id.as_str(), settings.show_file, settings.show_folder), ("1", false, true));
        assert_eq!((settings.name.as_str(), settings.logo), ("", Logo::Hermuxcode));
        let chosen: Settings = serde_json::from_str(r#"{"name":"Code","logo":"file_type"}"#).unwrap();
        assert_eq!((chosen.name.as_str(), chosen.logo), ("Code", Logo::FileType));
        let activity = r#"{"event":"activity","folder":null,"file":"C:\\a.rs","language":"Rust"}"#;
        let Message::Activity(state) = serde_json::from_str(activity).unwrap() else { panic!() };
        assert_eq!((state.folder, state.file.as_deref()), (None, Some(r"C:\a.rs")));
        assert!(matches!(serde_json::from_str(r#"{"event":"later","x":1}"#).unwrap(), Message::Unknown));
    }
}
