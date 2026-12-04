//! The displayed return type of a member declaration.

/// The text after a member's access and modifier keywords, from which its return type reads.
pub(crate) struct ReturnText<'a> {
    rest: &'a str,
    kind: &'a str,
}

impl<'a> ReturnText<'a> {
    pub(crate) fn new(rest: &'a str, kind: &'a str) -> Self {
        Self { rest, kind }
    }

    /// The displayed return type, or `None` for constructors and for members without one.
    pub(crate) fn text(&self) -> Option<String> {
        let s = self.rest.trim();
        match self.kind {
            "constructor" => None,
            "operator" => {
                let i = s.find("operator ")?;
                let before = s[..i].trim();
                if before.is_empty() || before == "implicit" || before == "explicit" {
                    let after = &s[i + "operator ".len()..];
                    let end = after.find('(').unwrap_or(after.len());
                    Some(after[..end].trim().to_string()).filter(|t| !t.is_empty())
                } else {
                    Some(before.to_string())
                }
            }
            _ => {
                let s = s.strip_prefix("event ").unwrap_or(s);
                let end = s.find(['(', '{', ';', '=', '[']).unwrap_or(s.len());
                let head = s[..end].trim();
                let ty = if self.kind == "property" && s[end..].starts_with('[') {
                    head.strip_suffix("this").unwrap_or(head).trim()
                } else {
                    head.rfind(char::is_whitespace)
                        .map_or("", |i| head[..i].trim())
                };
                (!ty.is_empty()).then(|| ty.to_string())
            }
        }
    }
}
