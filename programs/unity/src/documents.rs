use std::collections::HashMap;

use serde::Deserialize;

use crate::unity_project::{is_in_unity_project, path_of};

/// As the protocol counts: lines from zero, and characters in units of UTF-16.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Position {
    pub line: usize,
    pub character: usize,
}

/// The open scripts of Unity projects.
#[derive(Default)]
pub struct Documents {
    texts: HashMap<String, String>,
}

impl Documents {
    pub fn open(&mut self, uri: &str, text: &str) {
        if path_of(uri).is_some_and(|path| is_in_unity_project(&path)) {
            self.texts.insert(uri.to_owned(), text.to_owned());
        }
    }

    pub fn change(&mut self, uri: &str, text: &str) {
        if let Some(known) = self.texts.get_mut(uri) {
            text.clone_into(known);
        }
    }

    pub fn close(&mut self, uri: &str) {
        self.texts.remove(uri);
    }

    /// The text with the byte offset of a position in it.
    pub fn find(&self, uri: &str, position: Position) -> Option<(&str, usize)> {
        let text = self.texts.get(uri)?;
        Some((text, offset_of(text, position)?))
    }
}

fn offset_of(text: &str, position: Position) -> Option<usize> {
    let mut lines = text.split_inclusive('\n');
    let start: usize = lines.by_ref().take(position.line).map(str::len).sum();
    let line = lines.next().unwrap_or("").trim_end_matches(['\r', '\n']);
    if position.line > text.matches('\n').count() {
        return None;
    }
    let mut units = 0;
    for (offset, character) in line.char_indices() {
        if units >= position.character {
            return Some(start + offset);
        }
        units += character.len_utf16();
    }
    Some(start + line.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_count_utf_16() {
        let offset = |line, character| offset_of("a\r\n😀b\n", Position { line, character });
        assert_eq!([offset(0, 1), offset(0, 9), offset(1, 0), offset(1, 2), offset(1, 3)].map(Option::unwrap), [1, 1, 3, 7, 8]);
        assert_eq!((offset(2, 0), offset(3, 0)), (Some(9), None));
    }
}
