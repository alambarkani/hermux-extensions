use std::path::{Path, PathBuf};

const VERSION_FILE: &str = "ProjectSettings/ProjectVersion.txt";

/// Scripts elsewhere are ordinary C#, which Unity sends nothing to.
pub fn is_in_unity_project(file: &Path) -> bool {
    file.ancestors().skip(1).any(|folder| folder.join(VERSION_FILE).is_file())
}

/// Returns nothing for documents that are not files.
pub fn path_of(uri: &str) -> Option<PathBuf> {
    let path = decoded(uri.strip_prefix("file://")?)?;
    // A drive follows the slash in `file:///C:/game/Player.cs`.
    let has_drive = path.as_bytes().get(2) == Some(&b':');
    Some(PathBuf::from(if has_drive { &path[1..] } else { &path }))
}

fn decoded(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        if first == b'%' {
            let code = std::str::from_utf8(after.get(..2)?).ok()?;
            bytes.push(u8::from_str_radix(code, 16).ok()?);
            rest = &after[2..];
        } else {
            bytes.push(first);
            rest = after;
        }
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_read_from_addresses() {
        assert_eq!(path_of("file:///C%3A/My%20Game/%C3%A4.cs"), Some(PathBuf::from("C:/My Game/ä.cs")));
        assert_eq!(path_of("file:///home/game/a.cs"), Some(PathBuf::from("/home/game/a.cs")));
        assert_eq!(path_of("untitled:a"), None);
        assert_eq!(path_of("file:///%"), None);
    }
}
