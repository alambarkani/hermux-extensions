//! The pictures that Discord shows. It loads them itself, so they are addresses.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

pub const HERMUXCODE: &str =
    "https://raw.githubusercontent.com/alambarkani/hermux-code/main/assets/branding/HermuxCode_AppIcon.png";
const FILE_TYPES_FOLDER: &str =
    "https://raw.githubusercontent.com/alambarkani/hermux-extensions/main/programs/discord-presence/logos";

/// Made by `make-logos.ps1`, together with the pictures.
#[derive(Deserialize)]
struct FileTypes {
    default: String,
    extensions: HashMap<String, String>,
    names: HashMap<String, String>,
}

static FILE_TYPES: LazyLock<FileTypes> =
    LazyLock::new(|| serde_json::from_str(include_str!("file-types.json")).expect("the bundled list is valid JSON"));

pub fn of_file_type(file_name: &str) -> String {
    format!("{FILE_TYPES_FOLDER}/{}.png", logo_name(file_name))
}

/// Chooses like the editor does: longer extensions such as `d.ts` win over shorter ones.
fn logo_name(file_name: &str) -> &'static str {
    let name = file_name.to_lowercase();
    let by_extension = || name.match_indices('.').find_map(|(dot, _)| FILE_TYPES.extensions.get(&name[dot + 1..]));
    FILE_TYPES
        .names
        .get(&name)
        .or_else(|| FILE_TYPES.extensions.get(&name))
        .or_else(by_extension)
        .unwrap_or(&FILE_TYPES.default)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn files_get_the_logo_of_their_type() {
        assert_eq!(logo_name("main.rs"), "rust");
        assert_eq!(logo_name("Dockerfile"), "docker");
        assert_eq!(logo_name("unknown.zzz"), "default");
    }

    #[test]
    fn every_file_type_has_a_picture() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("logos");
        let types = &*FILE_TYPES;
        for name in types.extensions.values().chain(types.names.values()).chain([&types.default]) {
            assert!(folder.join(format!("{name}.png")).is_file(), "{name}");
        }
    }
}
