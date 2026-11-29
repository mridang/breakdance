//! Reading type text into a `TypeRef`, with its origin decided by the context.

use super::context::Ctx;
use super::generics::split_top;
use crate::model::{Origin, TypeRef};

pub(crate) const PRIMS: &[&str] = &[
    "int", "long", "short", "byte", "char", "boolean", "float", "double", "void",
];

pub(crate) fn parse_type(raw: &str, cx: &Ctx, nullable: bool) -> TypeRef {
    let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut t = parse_inner(&text, cx);
    let base = text.trim_end_matches("[]");
    if nullable {
        t.nullable = Some(true);
    } else if PRIMS.contains(&base) && base != "void" && base == text {
        t.nullable = Some(false);
    }
    t
}

pub(crate) fn parse_inner(text: &str, cx: &Ctx) -> TypeRef {
    let mut t = TypeRef::text(text);
    if let Some(elem) = text.strip_suffix("[]") {
        let e = parse_inner(elem, cx);
        t.origin = e.origin;
        t.target = e.target;
        t.args = e.args;
        return t;
    }
    if text.starts_with('?') {
        if let Some(b) = text
            .split_once(" extends ")
            .or_else(|| text.split_once(" super "))
        {
            let a = parse_inner(b.1, cx);
            t.origin = a.origin;
            t.args = vec![a];
        }
        return t;
    }
    let (base, args) = match text.find('<') {
        Some(i) if text.ends_with('>') => {
            let args = split_top(&text[i + 1..text.len() - 1]);
            (
                &text[..i],
                args.into_iter().map(|a| parse_inner(a, cx)).collect(),
            )
        }
        Some(_) => (text, vec![]),
        None => (text, vec![]),
    };
    t.args = args;
    let own_package = !cx.package.is_empty() && base.starts_with(&format!("{}.", cx.package));
    if cx.vars.iter().any(|v| v == base) {
        t.origin = Origin::TypeParam;
    } else if PRIMS.contains(&base) || base.starts_with("java.") || base.starts_with("jdk.") {
        t.origin = Origin::Builtin;
    } else if cx.types.contains(base) {
        t.origin = Origin::Internal;
        t.target = Some(base.to_string());
    } else if own_package {
        t.origin = Origin::Internal;
    } else if base.contains('.') {
        t.origin = Origin::External;
    }
    t
}
