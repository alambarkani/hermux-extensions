use serde_json::{Value, json};

use crate::code_outline::{CodeOutline, is_word};
use crate::declaration::Declaration;
use crate::messages::{Message, messages_for};

const KIND_METHOD: u32 = 2;
const FORMAT_SNIPPET: u32 = 2;

/// Suggests the messages that the class around a place does not handle yet.
pub fn suggestions(text: &str, offset: usize) -> Vec<Value> {
    let outline = CodeOutline::new(text);
    let word_start = offset - text[..offset].chars().rev().take_while(|sign| is_word(*sign)).map(char::len_utf8).sum::<usize>();
    let Some(member) = outline.member_at(word_start) else {
        return Vec::new();
    };
    let Some(declaration) = Declaration::read(member.before) else {
        return Vec::new();
    };
    messages_for(member.class, &outline)
        .into_iter()
        .filter(|message| !is_declared(&outline, word_start, &message.name))
        .filter_map(|message| Some(suggestion(message, &declaration.completed_by(message)?)))
        .collect()
}

fn suggestion(message: &Message, missing: &str) -> Value {
    let body = if message.returns_nothing() { "$0" } else { "return $0;" };
    json!({
        "label": message.name,
        "kind": KIND_METHOD,
        "detail": message.signature(),
        "labelDetails": { "description": "Unity message" },
        "documentation": { "kind": "markdown", "value": message.documentation() },
        "insertText": format!("{missing}{}({})\n{{\n\t{body}\n}}", message.name, message.parameters),
        "insertTextFormat": FORMAT_SNIPPET,
    })
}

/// Whether the class around a place already has a method with this name.
fn is_declared(outline: &CodeOutline, place: usize, name: &str) -> bool {
    let code = outline.code();
    let class = outline.member_at(place).map(|member| member.class);
    code.match_indices(name).any(|(start, _)| {
        let end = start + name.len();
        let is_whole_word = !code[..start].ends_with(is_word) && code[end..].trim_start().starts_with('(');
        let member = outline.member_at(start).filter(|_| is_whole_word && start != place);
        member.is_some_and(|member| {
            Some(&member.class) == class.as_ref()
                && Declaration::read(member.before).is_some_and(|declaration| declaration.is_of_method())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The place is where the code has a `|`.
    fn inserted(code: &str, label: &str) -> Option<String> {
        let offset = code.find('|').unwrap();
        let suggestions = suggestions(&code.replace('|', ""), offset);
        let found = suggestions.iter().find(|suggestion| suggestion["label"] == label)?;
        Some(found["insertText"].as_str().unwrap().to_owned())
    }

    #[test]
    fn messages_are_inserted_as_whole_methods() {
        let code = "class A : MonoBehaviour\n{\n    OnC|\n}\n";
        let expected = "private void OnCollisionEnter(Collision collision)\n{\n\t$0\n}";
        assert_eq!(inserted(code, "OnCollisionEnter").as_deref(), Some(expected));
        let code = "class A : MonoBehaviour { private void OnC| }";
        assert_eq!(inserted(code, "OnCollisionEnter").as_deref(), expected.strip_prefix("private void "));
        let code = "class A : Editor { | }";
        assert_eq!(inserted(code, "HasFrameBounds").as_deref(), Some("private bool HasFrameBounds()\n{\n\treturn $0;\n}"));
    }

    #[test]
    fn messages_that_the_class_handles_are_left_out() {
        assert_eq!(inserted("class A : B { void Update() { } Up| }", "Update"), None);
        assert!(inserted("class A : B { void Start() { Update(); } Up| }", "Update").is_some());
        assert!(inserted("class C : B { void Update() { } } class A : B { Up| }", "Update").is_some());
        assert!(inserted("class A : B { void LateUpdate() { } Up| }", "Update").is_some());
        assert!(inserted("class A : B { void Update|() { } }", "Update").is_some());
    }

    #[test]
    fn nothing_is_suggested_where_no_method_can_start() {
        for code in ["class A : B { int a = Up| }", "class A : B { void C() { Up| } }", "class A : B { void C(Up|) }", "Up|"] {
            assert_eq!(inserted(code, "Update"), None, "{code}");
        }
    }
}
