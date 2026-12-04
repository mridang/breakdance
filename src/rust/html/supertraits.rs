//! Rustdoc HTML conversion of a trait's supertraits.

use super::*;
use crate::model::Supertype;

/// Adds the supertraits of a trait: the `: A + B` list after its name, and the bounds of a
/// `where Self: C` clause. Rustdoc renders both, so either spelling gives the same `extends`
/// entries.
pub(crate) fn supertraits(after: &str, wheres: &str, sc: &Scope, out: &mut Vec<Supertype>) {
    let mut texts = match after.strip_prefix(':') {
        Some(body) => split_top(body.split('{').next().unwrap_or(""), '+'),
        None => vec![],
    };
    for (lhs, bounds) in where_pairs(wheres) {
        if lhs == "Self" {
            texts.extend(bounds);
        }
    }
    for t in texts.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
        let ty = type_ref(t, sc);
        if !out.iter().any(|s| s.ty.text == ty.text) {
            out.push(Supertype {
                relation: "extends".into(),
                ty,
            });
        }
    }
}
