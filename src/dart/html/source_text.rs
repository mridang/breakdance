//! The source text a member's declaration page shows: what it declares that the summary row leaves
//! out, such as a getter, a setter's parameter and the annotations before a declaration.

/// A declaration's source text, as the page shows it.
pub(crate) struct SourceText<'a>(&'a str);

impl<'a> SourceText<'a> {
    /// The source text of a declaration.
    pub(crate) fn new(text: &'a str) -> Self {
        Self(text)
    }

    /// Whether the declaration has `kw name` as two words (`get name`, `set name(`).
    pub(crate) fn declares(&self, kw: &str, name: &str) -> bool {
        let words: Vec<&str> = self
            .0
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
            .filter(|w| !w.is_empty())
            .collect();
        words.windows(2).any(|w| w[0] == kw && w[1] == name)
    }

    /// The parameter name in a setter declaration (`set name(Type value);`).
    pub(crate) fn setter_param(&self, name: &str) -> Option<String> {
        let flat = self.0.split_whitespace().collect::<Vec<_>>().join(" ");
        let head = format!("set {name}(");
        let at = flat.find(&head)? + head.len();
        let mut depth = 1usize;
        let mut end = None;
        for (i, c) in flat[at..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(at + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let inner = &flat[at..end?];
        let last: String = inner
            .chars()
            .rev()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        (!last.is_empty()).then_some(last)
    }

    /// The annotations written before the declaration, without the `@` and with their arguments
    /// (`Deprecated('use x')`), and whether the declaration is a `factory`.
    pub(crate) fn leading_annotations(&self) -> (Vec<String>, bool) {
        let mut rest = self.0.trim_start();
        let mut anns = vec![];
        while let Some(after_at) = rest.strip_prefix('@') {
            let name_end = after_at
                .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                .unwrap_or(after_at.len());
            let mut ann = after_at[..name_end].to_string();
            rest = after_at[name_end..].trim_start();
            if rest.starts_with('(') {
                let end = closing_paren(rest);
                ann.push_str(&rest[..end]);
                rest = rest[end..].trim_start();
            }
            if !ann.is_empty() {
                anns.push(ann);
            }
        }
        let factory = rest.split_whitespace().next() == Some("factory");
        (anns, factory)
    }
}

/// The byte length of the balanced parenthesis group at the start of `text`, or the whole text.
fn closing_paren(text: &str) -> usize {
    let mut depth = 0usize;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    text.len()
}
