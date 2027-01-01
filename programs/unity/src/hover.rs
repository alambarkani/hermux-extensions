use crate::code_outline::{CodeOutline, is_word};
use crate::declaration::Declaration;
use crate::messages::messages_for;

/// Explains a message where a script handles it, in Markdown.
pub fn explanation(text: &str, offset: usize) -> Option<String> {
    let outline = CodeOutline::new(text);
    let code = outline.code();
    let start = code[..offset].rfind(|sign| !is_word(sign)).map_or(0, |index| {
        index + code[index..].chars().next().map_or(0, char::len_utf8)
    });
    let end = code[offset..].find(|sign| !is_word(sign)).map_or(code.len(), |index| offset + index);
    if !code[end..].trim_start().starts_with('(') {
        return None;
    }
    let member = outline.member_at(start)?;
    Declaration::read(member.before).filter(Declaration::is_of_method)?;
    let message = messages_for(member.class, &outline).into_iter().find(|message| message.name == code[start..end])?;
    Some(message.documentation())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The place is where the code has a `|`.
    fn explained(code: &str) -> Option<String> {
        explanation(&code.replace('|', ""), code.find('|').unwrap())
    }

    #[test]
    fn messages_are_explained_where_they_are_handled() {
        let text = explained("class A : MonoBehaviour { private void Up|date() { } }").unwrap();
        assert!(text.contains("every frame") && text.contains("MonoBehaviour.Update.html"), "{text}");
        for end in ["|Update", "Update|"] {
            assert!(explained(&format!("class A : B {{ void {end}() {{ }} }}")).is_some());
        }
    }

    #[test]
    fn other_names_are_left_to_others() {
        for code in [
            "class A : B { void Start() { Up|date(); } }", "class A { void Up|date() { } }", "class A : B { int Up|date; }",
            "class A : B { void Hi|t() { } }", "// void Up|date()", "|",
        ] {
            assert_eq!(explained(code), None, "{code}");
        }
    }
}
