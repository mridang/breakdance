//! Reads a function or method declaration from a page into a function spec.

use super::links::Links;
use super::qualify::qualify;
use super::scan::{ident_prefix, is_ident, matching, top_space};
use super::signature::{parse_sig, type_param_decls};
use crate::base::html::collapse_whitespace;
use crate::go::dump::FuncSpec;
use crate::go::text::recv_tparams;

pub(crate) fn parse_func(
    decl: &str,
    doc: &str,
    vis: &str,
    own: &str,
    links: &Links,
) -> Option<FuncSpec> {
    let d = collapse_whitespace(decl);
    let rest = d.strip_prefix("func ")?;
    let (recv_raw, rest) = if rest.starts_with('(') {
        let i = matching(rest, '(', ')')?;
        let inner = rest[1..i].trim();
        let ty = match top_space(inner) {
            Some(j) if is_ident(&inner[..j]) => inner[j..].trim(),
            _ => inner,
        };
        (Some(ty.to_string()), rest[i + 1..].trim_start())
    } else {
        (None, rest)
    };
    let name = ident_prefix(rest);
    let mut rest = &rest[name.len()..];
    let mut tps = vec![];
    if rest.starts_with('[') {
        let i = matching(rest, '[', ']')?;
        tps = type_param_decls(&rest[1..i], own, links);
        rest = &rest[i + 1..];
    }
    let mut scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
    let recv_tps = recv_raw.as_deref().and_then(recv_tparams);
    scope.extend(recv_tps.unwrap_or_default());
    let sig = parse_sig(rest, tps, &scope, own, links)?;
    Some(FuncSpec {
        name: name.to_string(),
        ptr_recv: recv_raw.as_deref().is_some_and(|r| r.starts_with('*')),
        recv: recv_raw
            .map(|r| {
                let names = recv_tparams(&r).unwrap_or_default();
                qualify(&r, own, links, &names)
            })
            .unwrap_or_default(),
        sig,
        deprecated: String::new(),
        doc: doc.to_string(),
        visibility: vis.to_string(),
    })
}
