//! Builds the type reference of an annotation written as page text: its text, its origin and
//! whether it is nullable. A page gives no generic arguments for a type written as text.

use super::Ctx;
use super::helpers::{is_quoted, unquote};
use crate::model::TypeRef;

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
