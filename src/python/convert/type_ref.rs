//! Builds the type reference of an annotation written as page text: its text, its origin and
//! whether it is nullable. A page gives no generic arguments for a type written as text.

use super::Ctx;
use crate::model::TypeRef;

/// The text inside a quoted annotation, with its prefix and quotes removed and escapes read.
fn unquote(s: &str) -> String {
    let t = s
        .trim()
        .trim_start_matches(['r', 'b', 'f', 'R', 'B', 'F', 'u', 'U']);
    for q in ["\"\"\"", "'''", "\"", "'"] {
        if t.len() >= 2 * q.len() && t.starts_with(q) && t.ends_with(q) {
            return t[q.len()..t.len() - q.len()]
                .replace("\\n", "\n")
                .replace("\\'", "'")
                .replace("\\\"", "\"");
        }
    }
    s.trim().to_string()
}

/// Whether the text is one string literal, opened and closed by the same quote.
fn is_quoted(s: &str) -> bool {
    let t = s.trim();
    t.len() >= 2
        && (t.starts_with('\'') || t.starts_with('"'))
        && t.ends_with(t.chars().next().unwrap())
}

impl<'a> Ctx<'a> {
    /// The type reference of an annotation, or none when the page gives no annotation.
    pub(super) fn opt_type_ref(&self, scope: &str, text: Option<&str>) -> Option<TypeRef> {
        text.map(|t| self.type_ref(scope, t))
    }

    /// The type reference of an annotation as written.
    pub(super) fn type_ref(&self, scope: &str, text: &str) -> TypeRef {
        let t = if is_quoted(text) {
            unquote(text)
        } else {
            text.trim().to_string()
        };
        let head: String = t
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
            .collect();
        let mut r = TypeRef::text(t.clone());
        if !head.is_empty() && (head.len() == t.len() || t[head.len()..].starts_with('[')) {
            let (origin, target) = self.origin_of(scope, &head);
            r.origin = origin;
            r.target = target;
        }
        if t == "None" || t.starts_with("Optional[") || t.contains("| None") || t.contains("None |")
        {
            r.nullable = Some(true);
        }
        r
    }
}
