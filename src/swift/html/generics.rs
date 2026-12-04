//! `swiftGenerics` read from a rendered declaration: its generic parameters and its `where` clause.

use super::sig::{Fragment, FragmentKind};
use serde_json::{Value, json};

/// The generic parameter tokens (`<T, U>`) and the `where` clause, which DocC writes in full
/// (`where T : Hashable`, `where T == U`). `None` when neither is present.
pub(super) fn generics(decl: &[Fragment]) -> Option<Value> {
    let mut names: Vec<&str> = Vec::new();
    for f in decl
        .iter()
        .filter(|f| f.kind == FragmentKind::GenericParameter)
    {
        let name = f.spelling.as_str();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let text: String = decl.iter().map(|f| f.spelling.as_str()).collect();
    let constraints: Vec<Value> = text
        .split_once(" where ")
        .map(|(_, clause)| clause.split(", ").filter_map(constraint).collect())
        .unwrap_or_default();
    if names.is_empty() && constraints.is_empty() {
        return None;
    }
    let parameters: Vec<Value> = names
        .iter()
        .enumerate()
        .map(|(i, n)| json!({"name": n, "index": i, "depth": 0}))
        .collect();
    Some(json!({"parameters": parameters, "constraints": constraints}))
}

/// One requirement of a `where` clause: `T : Hashable` is a conformance, `T == U` a same-type
/// requirement.
fn constraint(text: &str) -> Option<Value> {
    let (kind, lhs, rhs) = match text.split_once(" == ") {
        Some((l, r)) => ("sameType", l, r),
        None => {
            let (l, r) = text.split_once(" : ")?;
            ("conformance", l, r)
        }
    };
    Some(json!({"kind": kind, "lhs": lhs.trim(), "rhs": rhs.trim()}))
}
