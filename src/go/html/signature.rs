//! Reads a function signature and its type parameters from a declaration.

use super::links::Links;
use super::params::{parse_params, qualify_all};
use super::scan::matching;
use crate::go::dump::{NamedSpec, SignatureSpec};

pub(crate) fn parse_sig(
    s: &str,
    type_params: Vec<NamedSpec>,
    scope: &[String],
    own: &str,
    links: &Links,
) -> Option<SignatureSpec> {
    let s = s.trim();
    let close = matching(s, '(', ')')?;
    let (mut params, variadic) = parse_params(&s[1..close]);
    qualify_all(&mut params, own, links, scope);
    let res = s[close + 1..].trim();
    let mut results = if res.is_empty() {
        vec![]
    } else if res.starts_with('(') {
        parse_params(&res[1..matching(res, '(', ')')?]).0
    } else {
        vec![NamedSpec {
            name: String::new(),
            ty: res.to_string(),
        }]
    };
    qualify_all(&mut results, own, links, scope);
    Some(SignatureSpec {
        type_params,
        params,
        results,
        variadic,
    })
}

pub(crate) fn type_param_decls(inner: &str, own: &str, links: &Links) -> Vec<NamedSpec> {
    let (mut tps, _) = parse_params(inner);
    let scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
    qualify_all(&mut tps, own, links, &scope);
    tps
}
