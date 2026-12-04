//! A parameter or result list, split into its named or unnamed entries.

use super::code::Code;
use crate::languages::go::dump::NamedSpec;
use crate::languages::go::text::split_top;

/// The text between the parentheses of a parameter or result list.
pub struct ParamList<'a>(pub &'a str);

impl ParamList<'_> {
    /// The entries in order, and whether the last one is variadic. A variadic `...T` is read as
    /// `[]T`.
    pub fn parse(&self) -> (Vec<NamedSpec>, bool) {
        let mut items: Vec<(Option<String>, Option<String>)> = vec![];
        for piece in split_top(self.0, ',') {
            let named = Code(&piece).top_space().and_then(|i| {
                let (n, t) = (&piece[..i], piece[i..].trim());
                (Code(n).is_ident()
                    && !matches!(n, "func" | "map" | "chan" | "struct" | "interface"))
                .then(|| (n.to_string(), t.to_string()))
            });
            items.push(match named {
                Some((n, t)) => (Some(n), Some(t)),
                None if Code(&piece).is_ident() => (Some(piece), None),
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
}
