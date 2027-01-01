use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::code_outline::{Class, CodeOutline};

static MESSAGES: LazyLock<BTreeMap<String, Vec<Message>>> = LazyLock::new(|| {
    let mut classes: BTreeMap<String, Vec<Message>> =
        serde_json::from_str(include_str!("messages.json")).expect("the bundled messages are valid");
    for (class, messages) in &mut classes {
        messages.iter_mut().for_each(|message| message.class.clone_from(class));
    }
    classes
});

/// Classes without messages that scripts often derive from. All unknown ones may lead to
/// `MonoBehaviour`, which cannot be told from a single file.
const CLASSES_WITHOUT_MESSAGES: [&str; 14] = [
    "Attribute", "CustomEditorTool", "DecoratorDrawer", "EditorTool", "EventArgs", "Exception", "Manipulator",
    "Object", "PlayableAsset", "PlayableBehaviour", "PropertyAttribute", "PropertyDrawer", "UnityEvent", "VisualElement",
];
const DEFAULT_CLASS: &str = "MonoBehaviour";

/// A method that Unity calls by its name.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    #[serde(skip)]
    pub class: String,
    pub name: String,
    #[serde(default)]
    pub parameters: String,
    returns: Option<String>,
    modifiers: Option<String>,
    #[serde(default)]
    pub can_be_coroutine: bool,
    pub summary: String,
}

impl Message {
    pub fn returned(&self) -> &str {
        self.returns.as_deref().unwrap_or("void")
    }

    pub fn returns_nothing(&self) -> bool {
        self.returns.is_none()
    }

    pub fn modifiers(&self) -> &str {
        self.modifiers.as_deref().unwrap_or("private")
    }

    pub fn is_static(&self) -> bool {
        self.modifiers().contains("static")
    }

    pub fn is_override(&self) -> bool {
        self.modifiers().contains("override")
    }

    pub fn signature(&self) -> String {
        format!("{} {}({})", self.returned(), self.name, self.parameters)
    }

    /// Markdown.
    pub fn documentation(&self) -> String {
        let address = format!("https://docs.unity3d.com/ScriptReference/{}.{}.html", self.class, self.name);
        format!("{}\n\n[Unity documentation]({address})", self.summary)
    }
}

/// The messages of a class and of those that it derives from, as far as the file shows them.
pub fn messages_for(class: Class, outline: &CodeOutline) -> Vec<&'static Message> {
    let mut seen = vec![class.name.clone()];
    let mut base = class.base;
    while let Some(name) = base {
        match outline.class_named(&name) {
            Some(class) if !seen.contains(&name) => {
                seen.push(name);
                base = class.base;
            }
            _ => return messages_of(&name),
        }
    }
    Vec::new()
}

/// Takes the name of a class that Unity brings, or of an unknown one.
pub fn messages_of(class: &str) -> Vec<&'static Message> {
    let names: &[&str] = match class {
        "ScriptableObject" => &["ScriptableObject"],
        "Editor" => &["Editor", "ScriptableObject"],
        "EditorWindow" => &["EditorWindow", "ScriptableObject"],
        "ScriptableWizard" => &["ScriptableWizard", "EditorWindow", "ScriptableObject"],
        "StateMachineBehaviour" => &["StateMachineBehaviour"],
        "AssetPostprocessor" => &["AssetPostprocessor"],
        name if CLASSES_WITHOUT_MESSAGES.contains(&name) => &[],
        _ => &[DEFAULT_CLASS],
    };
    let mut messages: Vec<&Message> = Vec::new();
    for message in names.iter().filter_map(|name| MESSAGES.get(*name)).flatten() {
        if messages.iter().all(|known| known.name != message.name) {
            messages.push(message);
        }
    }
    messages
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(code: &str) -> Vec<&'static str> {
        let outline = CodeOutline::new(code);
        let class = outline.class_named("A").unwrap();
        messages_for(class, &outline).into_iter().map(|message| message.name.as_str()).collect()
    }

    #[test]
    fn messages_depend_on_the_base() {
        assert!(names("class A : MonoBehaviour {").contains(&"OnCollisionEnter"));
        assert!(names("class A : Enemy {").contains(&"Update"));
        assert!(!names("class A : ScriptableObject {").contains(&"Update"));
        assert_eq!(names("class A : EditorWindow {").iter().filter(|name| **name == "OnDestroy").count(), 1);
        for silent in ["class A {", "class A : IThing {", "class A : Exception {"] {
            assert!(names(silent).is_empty(), "{silent}");
        }
    }

    #[test]
    fn bases_in_the_same_file_are_followed_even_in_circles() {
        assert!(!names("class B : ScriptableObject { } class A : B {").contains(&"Update"));
        assert!(names("class B { } class A : B {").is_empty());
        assert!(names("class B : A { } class A : B {").contains(&"Update"));
    }

    #[test]
    fn all_messages_are_described_once() {
        for (class, messages) in &*MESSAGES {
            let mut names: Vec<&str> = messages.iter().map(|message| message.name.as_str()).collect();
            names.sort_unstable();
            let count = names.len();
            names.dedup();
            assert_eq!(names.len(), count, "{class}");
            assert!(messages.iter().all(|message| message.summary.ends_with('.')), "{class}");
        }
    }
}
