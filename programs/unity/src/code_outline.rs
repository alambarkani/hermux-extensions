//! Finds out where in the types of a script something is. This goes by braces and keywords only,
//! because code is incomplete while somebody types.

const TYPE_KEYWORDS: [&str; 4] = ["class", "struct", "record", "interface"];

/// Code in which comments, strings and directives are blank, with everything else in its place.
pub struct CodeOutline {
    code: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Class {
    pub name: String,
    /// Without its namespace and type arguments, and not for interfaces.
    pub base: Option<String>,
}

/// A place directly inside of a class, outside of its methods.
pub struct ClassMember<'a> {
    pub class: Class,
    /// The code of the same member in front of the place.
    pub before: &'a str,
}

enum Block {
    Class(Class),
    Other,
}

impl CodeOutline {
    pub fn new(text: &str) -> Self {
        Self { code: blank_text(text) }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn member_at(&self, offset: usize) -> Option<ClassMember<'_>> {
        let mut blocks = Vec::new();
        let mut start = 0;
        for (index, sign) in self.code[..offset].char_indices() {
            match sign {
                '{' => blocks.push(block(&self.code[start..index])),
                '}' => {
                    blocks.pop();
                }
                ';' => {}
                _ => continue,
            }
            start = index + 1;
        }
        match blocks.pop()? {
            Block::Class(class) => Some(ClassMember { class, before: &self.code[start..offset] }),
            Block::Other => None,
        }
    }

    /// The class with this name, if the same file has it.
    pub fn class_named(&self, name: &str) -> Option<Class> {
        let headers = self.code.match_indices('{').map(|(end, _)| {
            let start = self.code[..end].rfind(['{', '}', ';']).map_or(0, |index| index + 1);
            block(&self.code[start..end])
        });
        headers
            .filter_map(|block| match block {
                Block::Class(class) => Some(class),
                Block::Other => None,
            })
            .find(|class| class.name == name)
    }
}

/// Takes what stands in front of an opening brace.
fn block(header: &str) -> Block {
    let declaration = without_constraints(header);
    let (front, bases) = declaration.split_once(':').unwrap_or((declaration, ""));
    let mut words = front.split(|sign: char| !is_word(sign)).filter(|word| !word.is_empty());
    let Some(keyword) = words.by_ref().find(|word| TYPE_KEYWORDS.contains(word)) else {
        return Block::Other;
    };
    if keyword != "class" {
        return Block::Other;
    }
    let name = words.next().unwrap_or_default().to_owned();
    Block::Class(Class { name, base: first_base(bases).filter(|base| !is_interface(base)) })
}

fn without_constraints(header: &str) -> &str {
    header.find(" where ").map_or(header, |index| &header[..index])
}

fn first_base(bases: &str) -> Option<String> {
    let base = bases.split([',', '<', '(']).next()?;
    let name = base.rsplit(['.', ':']).next()?.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

fn is_interface(name: &str) -> bool {
    let mut signs = name.chars();
    signs.next() == Some('I') && signs.next().is_some_and(char::is_uppercase)
}

pub fn is_word(sign: char) -> bool {
    sign.is_alphanumeric() || sign == '_'
}

fn blank_text(text: &str) -> String {
    let mut code = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(sign) = rest.chars().next() {
        let length = match text_length(rest, code.rsplit('\n').next().unwrap_or("")) {
            0 => {
                code.push(sign);
                rest = &rest[sign.len_utf8()..];
                continue;
            }
            length => length,
        };
        for byte in rest[..length].bytes() {
            code.push(if byte == b'\n' { '\n' } else { ' ' });
        }
        rest = &rest[length..];
    }
    code
}

/// How much at the start is a comment, a string or a directive.
fn text_length(rest: &str, line_before: &str) -> usize {
    let up_to = |end: &str, from: usize| rest[from..].find(end).map_or(rest.len(), |index| from + index + end.len());
    let line = rest.find('\n').unwrap_or(rest.len());
    if rest.starts_with("//") || (rest.starts_with('#') && line_before.trim().is_empty()) {
        return line;
    }
    if rest.starts_with("/*") {
        return up_to("*/", 2);
    }
    let prefix = rest.len() - rest.trim_start_matches(['$', '@']).len();
    let (signs, string) = rest.split_at(prefix);
    if string.starts_with("\"\"\"") {
        let quotes = string.len() - string.trim_start_matches('"').len();
        return up_to(&string[..quotes], prefix + quotes);
    }
    if string.starts_with('"') {
        return prefix + string_length(string, '"', signs.contains('@'));
    }
    if rest.starts_with('\'') {
        return string_length(rest, '\'', false);
    }
    0
}

fn string_length(string: &str, quote: char, is_verbatim: bool) -> usize {
    let mut signs = string.char_indices().skip(1).peekable();
    while let Some((index, sign)) = signs.next() {
        match sign {
            '\\' if !is_verbatim => {
                signs.next();
            }
            '\n' if !is_verbatim => return index,
            _ if sign == quote => {
                let is_doubled = is_verbatim && signs.peek().is_some_and(|(_, next)| *next == quote);
                if !is_doubled {
                    return index + 1;
                }
                signs.next();
            }
            _ => {}
        }
    }
    string.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The place is where the code has a `|`.
    fn member(code: &str) -> Option<(Class, String)> {
        let offset = code.find('|').unwrap();
        let outline = CodeOutline::new(&code.replace('|', ""));
        outline.member_at(offset).map(|member| (member.class, member.before.trim().to_owned()))
    }

    fn class(name: &str, base: Option<&str>) -> Class {
        Class { name: name.to_owned(), base: base.map(str::to_owned) }
    }

    #[test]
    fn places_in_classes_are_told_apart_from_places_in_methods() {
        let code = "using X;\nnamespace Game {\n[A(1)] public class Player : Unity.MonoBehaviour, IHit {\n int a = 1;\n ";
        let player = class("Player", Some("MonoBehaviour"));
        assert_eq!(member(&format!("{code}private void |")), Some((player.clone(), "private void".to_owned())));
        assert_eq!(member(&format!("{code}void A() {{ if (a) {{ }} }}|")), Some((player, String::new())));
        assert_eq!(member(&format!("{code}void A() {{ |")), None);
        assert_eq!(member(&format!("{code}struct B {{ |")), None);
        assert_eq!(member(&format!("{code}}} |")), None);
        assert_eq!(member("|"), None);
    }

    #[test]
    fn bases_are_read_without_interfaces_arguments_and_constraints() {
        let base = |header: &str| member(&format!("{header} {{|")).unwrap().0.base;
        assert_eq!(base("class A"), None);
        assert_eq!(base("class A : IDisposable"), None);
        assert_eq!(base("class A : Item, IDisposable").as_deref(), Some("Item"));
        assert_eq!(base("class A<T> : Base<T> where T : Item").as_deref(), Some("Base"));
        assert_eq!(base("class A<T> where T : Item"), None);
        assert_eq!(base("class A(int b) : Base(b)").as_deref(), Some("Base"));
        assert_eq!(base("class A : global::UnityEngine.MonoBehaviour").as_deref(), Some("MonoBehaviour"));
    }

    #[test]
    fn braces_in_text_do_not_count() {
        let texts = [
            "// }\n", "/* } \n } */", "\"}\\\"}\";", "@\"}\\\";", "@\"}\"\"}\";", "$\"{a}}}\";", "'}';", "'\\'';",
            "\"\"\"\n } \" \"\"\";", "\n  #region }\n", "\"ä}\";",
        ];
        for text in texts {
            assert!(member(&format!("class A : B {{ {text} |")).is_some(), "{text}");
            let outline = CodeOutline::new(text);
            assert_eq!(outline.code().len(), text.len());
        }
    }

    #[test]
    fn classes_are_found_by_name() {
        let outline = CodeOutline::new("class A : B { class C : D { } }");
        assert_eq!(outline.class_named("C"), Some(class("C", Some("D"))));
        assert_eq!(outline.class_named("B"), None);
    }
}
