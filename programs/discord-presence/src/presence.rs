use serde_json::{Value, json};

use crate::editor::{Logo, Settings, WorkState};
use crate::logo;

/// Discord refuses longer texts.
const MAX_TEXT_CHARS: usize = 128;

/// Describes the work as an activity of Discord. Only names are shown, never whole paths.
pub fn presence(settings: &Settings, state: &WorkState, started_at: u128) -> Value {
    let file = state.file.as_deref().map(|file| match settings.show_file {
        true => format!("Editing {}", name_of(file)),
        false => state.language.as_ref().map_or("Editing a file".to_owned(), |language| format!("Editing {language}")),
    });
    let folder = state
        .folder
        .as_deref()
        .filter(|_| settings.show_folder)
        .map(|folder| format!("In {}", name_of(folder)));
    let mut activity = json!({
        "details": shortened(&file.unwrap_or_else(|| "Looking around".to_owned())),
        "timestamps": {"start": started_at},
        "assets": picture(settings.logo, state),
    });
    if !settings.name.is_empty() {
        activity["name"] = json!(shortened(&settings.name));
    }
    if let Some(folder) = folder {
        activity["state"] = json!(shortened(&folder));
    }
    activity
}

fn picture(logo: Logo, state: &WorkState) -> Value {
    match (logo, &state.file) {
        (Logo::FileType, Some(file)) => json!({
            "large_image": logo::of_file_type(name_of(file)),
            "large_text": state.language.as_deref().unwrap_or("File"),
        }),
        _ => json!({"large_image": logo::HERMUXCODE, "large_text": "HermuxCode"}),
    }
}

fn name_of(path: &str) -> &str {
    let path = path.trim_end_matches(['/', '\\']);
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn shortened(text: &str) -> String {
    if text.chars().count() <= MAX_TEXT_CHARS {
        return text.to_owned();
    }
    text.chars().take(MAX_TEXT_CHARS - 1).chain(['…']).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(show_file: bool, show_folder: bool) -> Settings {
        Settings {
            application_id: String::new(),
            name: String::new(),
            logo: Logo::Hermuxcode,
            show_file,
            show_folder,
        }
    }

    fn state() -> WorkState {
        WorkState {
            folder: Some(r"C:\Users\me\secret-project".to_owned()),
            file: Some(r"C:\Users\me\secret-project\src\main.rs".to_owned()),
            language: Some("Rust".to_owned()),
        }
    }

    #[test]
    fn names_are_shown_without_their_paths() {
        let activity = presence(&settings(true, true), &state(), 5);
        assert_eq!((&activity["details"], &activity["state"]), (&json!("Editing main.rs"), &json!("In secret-project")));
        assert_eq!(activity["timestamps"]["start"], 5);
        assert!(!activity.to_string().contains("Users"));
        assert_eq!(presence(&settings(true, true), &WorkState::default(), 5)["details"], "Looking around");
    }

    #[test]
    fn hidden_names_do_not_appear_anywhere() {
        let activity = presence(&settings(false, false), &state(), 5);
        assert_eq!(activity["details"], "Editing Rust");
        let text = activity.to_string();
        assert!(!text.contains("main.rs") && !text.contains("secret-project"));
    }

    #[test]
    fn name_and_logo_can_be_chosen() {
        let usual = presence(&settings(true, true), &state(), 5);
        assert_eq!((usual.get("name"), &usual["assets"]["large_image"]), (None, &json!(logo::HERMUXCODE)));
        let chosen = Settings { name: "Code".to_owned(), logo: Logo::FileType, ..settings(true, true) };
        let activity = presence(&chosen, &state(), 5);
        assert_eq!((&activity["name"], &activity["assets"]["large_text"]), (&json!("Code"), &json!("Rust")));
        assert!(activity["assets"]["large_image"].as_str().unwrap().ends_with("/rust.png"));
        assert_eq!(presence(&chosen, &WorkState::default(), 5)["assets"]["large_image"], logo::HERMUXCODE);
    }

    #[test]
    fn long_names_are_shortened() {
        let long = WorkState { file: Some("ä".repeat(300)), ..WorkState::default() };
        let activity = presence(&settings(true, true), &long, 5);
        assert_eq!(activity["details"].as_str().unwrap().chars().count(), MAX_TEXT_CHARS);
    }
}
