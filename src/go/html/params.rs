//! Reads parameter lists and qualifies their types.

use super::links::Links;
use super::qualify::qualify;
use super::scan::{is_ident, top_space};
use crate::go::dump::NamedSpec;
use crate::go::text::split_top;

pub(crate) fn parse_params(s: &str) -> (Vec<NamedSpec>, bool) {
    let mut items: Vec<(Option<String>, Option<String>)> = vec![];
    for piece in split_top(s, ',') {
        let named = top_space(&piece).and_then(|i| {
            let (n, t) = (&piece[..i], piece[i..].trim());
            (is_ident(n) && !matches!(n, "func" | "map" | "chan" | "struct" | "interface"))
                .then(|| (n.to_string(), t.to_string()))
        });
        items.push(match named {
            Some((n, t)) => (Some(n), Some(t)),
            None if is_ident(&piece) => (Some(piece), None),
            None => (None, Some(piece)),
        });
    }
    let named_mode = items.iter().any(|(n, t)| n.is_some() && t.is_some());
    let mut out: Vec<NamedSpec> = vec![];
    let mut pending: Vec<String> = vec![];
    for (n, t) in items {
        match (n, t) {
            (Some(n), Some(t)) => {
                for p in pending.drain(..) {
                    out.push(NamedSpec {
                        name: p,
                        ty: t.clone(),
                    });
                }
                out.push(NamedSpec { name: n, ty: t });
            }
            (Some(n), None) if named_mode => pending.push(n),
            (Some(n), None) => out.push(NamedSpec {
                name: String::new(),
                ty: n,
            }),
            (None, Some(t)) => out.push(NamedSpec {
                name: String::new(),
                ty: t,
            }),
            (None, None) => {}
        }
    }
    let variadic = out.last().is_some_and(|p| p.ty.starts_with("..."));
    if variadic && let Some(p) = out.last_mut() {
        p.ty = format!("[]{}", &p.ty[3..]);
    }
    (out, variadic)
}

pub(crate) fn qualify_all(ps: &mut [NamedSpec], own: &str, links: &Links, scope: &[String]) {
    for p in ps {
        p.ty = qualify(&p.ty, own, links, scope);
    }
}
