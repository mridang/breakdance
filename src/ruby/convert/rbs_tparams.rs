//! Reads RBS type parameter lists: the variance, name and bound of each parameter.

use super::context::Ctx;
use crate::model::TypeParam;
use crate::ruby::text::split_top;

/// Splits one RBS type parameter (`unchecked out T < Bound`) into variance, name and bound.
pub(crate) fn split_tparam(p: &str) -> (Option<String>, String, Option<String>) {
    let mut p = p.trim();
    let mut variance = None;
    for w in ["unchecked ", "in ", "out "] {
        if let Some(r) = p.strip_prefix(w) {
            if w != "unchecked " {
                variance = Some(w.trim().to_string());
            }
            p = r.trim_start();
        }
    }
    match p.split_once('<') {
        Some((n, b)) => (variance, n.trim().to_string(), Some(b.trim().to_string())),
        None => (variance, p.trim().to_string(), None),
    }
}

/// Parses a comma-separated list of RBS type parameters, resolving each bound in the scope `scope`.
pub(crate) fn parse_tparams(s: &str, ctx: &Ctx, scope: &str) -> Vec<TypeParam> {
    let parts: Vec<(Option<String>, String, Option<String>)> =
        split_top(s, ',').iter().map(|p| split_tparam(p)).collect();
    let names: Vec<String> = parts.iter().map(|p| p.1.clone()).collect();
    parts
        .into_iter()
        .map(|(variance, name, bound)| TypeParam {
            name,
            bounds: bound
                .map(|b| vec![ctx.ty_in(&b, scope, &names)])
                .unwrap_or_default(),
            variance,
            default: None,
        })
        .collect()
}
