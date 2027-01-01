use crate::messages::Message;

const MODIFIERS: [&str; 10] =
    ["public", "private", "protected", "internal", "static", "virtual", "override", "sealed", "async", "new"];
const COROUTINE: &str = "IEnumerator";

/// What stands in front of the name of a method, which may still be typed.
pub struct Declaration<'a> {
    modifiers: Vec<&'a str>,
    returned: Option<&'a str>,
}

impl<'a> Declaration<'a> {
    /// Returns nothing if it cannot be a method.
    pub fn read(before: &'a str) -> Option<Self> {
        let words: Vec<&str> = without_attributes(before)?.split_whitespace().collect();
        let count = words.iter().take_while(|word| MODIFIERS.contains(word)).count();
        let (modifiers, rest) = words.split_at(count);
        let returned = match rest {
            [] => None,
            [returned] => Some(*returned),
            _ => return None,
        };
        Some(Self { modifiers: modifiers.to_vec(), returned })
    }

    /// What is missing in front of the name, or nothing if this cannot become the message.
    pub fn completed_by(&self, message: &Message) -> Option<String> {
        let wanted = message.returned();
        match (self.modifiers.as_slice(), self.returned) {
            ([], None) => Some(format!("{} {wanted} ", message.modifiers())),
            (modifiers, returned) => {
                let fits = !modifiers.contains(&"override") && modifiers.contains(&"static") == message.is_static();
                if !fits || message.is_override() {
                    return None;
                }
                match returned {
                    None => Some(format!("{wanted} ")),
                    Some(returned) => self.returns(returned, message).then(String::new),
                }
            }
        }
    }

    pub fn is_of_method(&self) -> bool {
        self.returned.is_some()
    }

    fn returns(&self, returned: &str, message: &Message) -> bool {
        let is_coroutine = message.can_be_coroutine && returned == COROUTINE;
        returned == message.returned() || is_coroutine
    }
}

fn without_attributes(before: &str) -> Option<&str> {
    let mut rest = before.trim_start();
    while let Some(attribute) = rest.strip_prefix('[') {
        let mut depth = 1;
        let end = attribute.find(|sign| {
            depth += match sign {
                '[' => 1,
                ']' => -1,
                _ => 0,
            };
            depth == 0
        })?;
        rest = attribute[end + 1..].trim_start();
    }
    Some(rest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::messages::messages_of;

    fn completed(before: &str, class: &str, name: &str) -> Option<String> {
        let message = messages_of(class).into_iter().find(|message| message.name == name).unwrap();
        Declaration::read(before)?.completed_by(message)
    }

    #[test]
    fn only_what_is_missing_is_added() {
        let start = |before: &str| completed(before, "MonoBehaviour", "Start");
        assert_eq!(start("\n  ").as_deref(), Some("private void "));
        assert_eq!(start("[A(new[] { 1 })]\n[B] ").as_deref(), Some("private void "));
        assert_eq!(start("protected virtual ").as_deref(), Some("void "));
        assert_eq!(start("private void ").as_deref(), Some(""));
        assert_eq!(start("IEnumerator ").as_deref(), Some(""));
        for other in ["int ", "static ", "override ", "private int a = ", "void A(", "[A "] {
            assert_eq!(start(other), None, "{other}");
        }
        assert_eq!(completed("IEnumerator ", "MonoBehaviour", "Update"), None);
    }

    #[test]
    fn static_and_overridden_messages_keep_their_modifiers() {
        let imported = |before: &str| completed(before, "AssetPostprocessor", "OnPostprocessAllAssets");
        assert_eq!(imported("").as_deref(), Some("private static void "));
        assert_eq!(imported("static ").as_deref(), Some("void "));
        assert_eq!(imported("private "), None);
        let entered = |before: &str| completed(before, "StateMachineBehaviour", "OnStateEnter");
        assert_eq!(entered("").as_deref(), Some("public override void "));
        assert_eq!(entered("public override "), None);
    }
}
