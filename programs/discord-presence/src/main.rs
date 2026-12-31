//! HermuxCode starts this program and tells it what is being worked on, which it shows in Discord.

mod discord;
mod editor;
mod logo;
mod presence;

use std::process::ExitCode;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use discord::{Connection, Failure, open_pipe};
use editor::{Message, Settings, WorkState};
use presence::presence;

/// Discord accepts five changes in twenty seconds.
const TIME_BETWEEN_CHANGES: Duration = Duration::from_secs(4);
/// Sending the same again notices when Discord was closed or started.
const TIME_BETWEEN_REPETITIONS: Duration = Duration::from_secs(15);

fn main() -> ExitCode {
    let messages = editor::listen();
    match run(&messages) {
        Ok(()) => ExitCode::SUCCESS,
        // HermuxCode shows this to the user.
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Only returns when something is wrong that waiting does not fix.
fn run(messages: &Receiver<Message>) -> Result<(), String> {
    let Ok(Message::Start { settings }) = messages.recv() else {
        return Err("This program is started by HermuxCode.".to_owned());
    };
    if settings.application_id.is_empty() {
        return Err("Set application_id in the manifest of the extension, as its README describes.".to_owned());
    }
    let started_at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    let mut state = WorkState::default();
    let mut connection = None;
    loop {
        wait_for_change(messages, &mut state);
        // Discord may not be running, which is no reason to disturb anybody.
        if let Err(Failure::Refused(reason)) = show(&mut connection, &settings, &state, started_at) {
            return Err(format!("Discord does not accept this extension: {reason}"));
        }
        thread::sleep(TIME_BETWEEN_CHANGES);
    }
}

/// Returns early once something has changed.
fn wait_for_change(messages: &Receiver<Message>, state: &mut WorkState) {
    let deadline = Instant::now() + TIME_BETWEEN_REPETITIONS;
    let before = state.clone();
    while *state == before {
        match messages.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Message::Activity(new)) => *state = new,
            Ok(Message::Start { .. } | Message::Unknown) => {}
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
        }
    }
    while let Ok(message) = messages.try_recv() {
        if let Message::Activity(new) = message {
            *state = new;
        }
    }
}

fn show(
    connection: &mut Option<Connection<std::fs::File>>,
    settings: &Settings,
    state: &WorkState,
    started_at: u128,
) -> Result<(), Failure> {
    let mut current = match connection.take() {
        Some(connection) => connection,
        None => Connection::open(open_pipe()?, &settings.application_id)?,
    };
    current.set_activity(&presence(settings, state, started_at))?;
    *connection = Some(current);
    Ok(())
}
