//! Rustdoc HTML conversion of type_ref, strip_qualifiers, head.

use super::*;
use crate::model::{Origin, TypeRef};

/// The type as a [`TypeRef`]. Origin and target come from the page's links when it has one,
/// and from the primitive and generic names otherwise.
pub(crate) fn type_ref(text: &str, sc: &Scope) -> TypeRef {
    let t = collapse_whitespace(text);
    let (origin, target) = head(&t, sc);
    let args = generic_args(&t).iter().map(|a| type_ref(a, sc)).collect();
    TypeRef {
        text: t,
        origin,
        target,
        args,
        nullable: None,
    }
}

/// `t` without the reference, pointer and qualifier words in front of its head type.
pub(crate) fn strip_qualifiers(mut t: &str) -> &str {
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

pub(crate) fn head(t: &str, sc: &Scope) -> (Origin, Option<String>) {
    let s = strip_qualifiers(t);
    if s.starts_with('(')
        || s.starts_with('[')
        || s.starts_with('!')
        || s.starts_with("fn(")
        || s.starts_with("fn ")
    {
        return (Origin::Builtin, None);
    }
    let name = ident_path(s);
    if name.is_empty() {
        return (Origin::Unknown, None);
    }
    if name == "Self" {
        return (Origin::Internal, sc.self_id.clone());
    }
    if name.contains("::") {
        return origin_of_path(&name, sc.krate);
    }
    if sc.params.iter().any(|p| *p == name) {
        return (Origin::TypeParam, None);
    }
    if PRIMITIVES.contains(&name.as_str()) {
        return (Origin::Builtin, None);
    }
    match sc.names.get(&name) {
        Some((o, t)) => (*o, t.clone()),
        None => (Origin::Unknown, None),
    }
}
