//! Reads a type as written into a [`TypeRef`], resolving its head against the scope it sits in.

use super::names::Resolved;
use super::scope::Scope;
use super::text::Text;
use crate::base::html::collapse_whitespace;
use crate::model::{Origin, TypeRef};

const PRIMITIVES: &[&str] = &[
    "bool", "char", "str", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16",
    "u32", "u64", "u128", "usize", "never",
];

impl Scope<'_> {
    /// The type as a [`TypeRef`]: its origin and target from the page's links, the generic
    /// parameters in scope or the primitive names, and its generic arguments read recursively.
    pub(crate) fn type_ref(&self, text: &str) -> TypeRef {
        let t = collapse_whitespace(text);
        let (origin, target) = self.resolve(&t);
        let args = Text(&t)
            .generic_args()
            .iter()
            .map(|a| self.type_ref(a))
            .collect();
        TypeRef {
            text: t,
            origin,
            target,
            args,
            nullable: None,
        }
    }

    fn resolve(&self, t: &str) -> (Origin, Option<String>) {
        let s = Text(t).unqualified();
        if s.starts_with(['(', '[', '!']) || s.starts_with("fn(") || s.starts_with("fn ") {
            return (Origin::Builtin, None);
        }
        let name = Text(s).ident_path();
        if name.is_empty() {
            return (Origin::Unknown, None);
        }
        if name == "Self" {
            return (Origin::Internal, self.self_id.clone());
        }
        if name.contains("::") {
            let Resolved { origin, target } = Resolved::of_path(&name, self.krate);
            return (origin, target);
        }
        if self.params.iter().any(|p| *p == name) {
            return (Origin::TypeParam, None);
        }
        if PRIMITIVES.contains(&name.as_str()) {
            return (Origin::Builtin, None);
        }
        match self.names.get(&name) {
            Some(r) => (r.origin, r.target.clone()),
            None => (Origin::Unknown, None),
        }
    }
}
