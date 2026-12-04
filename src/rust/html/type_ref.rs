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

impl<'s> Text<'s> {
    /// The text without the reference, pointer and qualifier words in front of its head type.
    pub(crate) fn unqualified(&self) -> &'s str {
        let mut t = self.0;
        loop {
            let before = t;
            t = t.trim_start();
            if let Some(r) = t.strip_prefix('&').or_else(|| t.strip_prefix('*')) {
                t = r;
            } else if t.starts_with('\'') {
                t = t.split_once(' ').map_or("", |x| x.1);
            }
            for kw in ["mut ", "dyn ", "impl ", "const ", "unsafe "] {
                if let Some(r) = t.strip_prefix(kw) {
                    t = r;
                    break;
                }
            }
            if t == before {
                return t;
            }
        }
    }

    /// The generic arguments (`Option<Box<T>>` gives `Box<T>`), lifetimes dropped. A tuple gives
    /// its elements and an array its element type.
    pub(crate) fn generic_args(&self) -> Vec<String> {
        let s = self.unqualified();
        let (open, array) = if s.starts_with('(') {
            (0, false)
        } else if s.starts_with('[') {
            (0, true)
        } else {
            let n = Text(s).ident_path().len();
            if !s[n..].starts_with('<') {
                return vec![];
            }
            (n, false)
        };
        let Some(close) = Text(s).matching(open) else {
            return vec![];
        };
        let inner = &s[open + 1..close];
        let parts = if array {
            Text(inner).split_top(';').into_iter().take(1).collect()
        } else {
            Text(inner).split_top(',')
        };
        parts.into_iter().filter(|p| !p.starts_with('\'')).collect()
    }
}
