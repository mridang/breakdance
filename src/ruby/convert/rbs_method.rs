//! Reads a whole RBS method type: its type parameters, parameters, block and return type.

use super::context::Ctx;
use super::rbs_params::{PParam, parse_param};
use super::rbs_tparams::parse_tparams;
use crate::model::TypeParam;
use crate::ruby::text::{matching, norm, split_top};

/// A parsed RBS method type: its type parameters, parameters, optional block and return text.
pub(crate) struct Parsed {
    pub(crate) tparams: Vec<TypeParam>,
    pub(crate) params: Vec<PParam>,
    pub(crate) block: Option<(bool, String)>,
    pub(crate) ret: String,
}

/// Parses a whole RBS method type, `[T] (params) { block } -> ret`, or none when it does not parse.
pub(crate) fn parse_method_type(s: &str, ctx: &Ctx, scope: &str) -> Option<Parsed> {
    let mut r = s.trim();
    let mut tparams = vec![];
    if r.starts_with('[') {
        let end = matching(r, 0)?;
        tparams = parse_tparams(&r[1..end], ctx, scope);
        r = r[end + 1..].trim_start();
    }
    let mut params = vec![];
    if r.starts_with('(') {
        let end = matching(r, 0)?;
        params = split_top(&r[1..end], ',')
            .iter()
            .map(|p| parse_param(p))
            .collect();
        r = r[end + 1..].trim_start();
    }
    let mut block = None;
    let opt = r.starts_with("?{");
    if opt || r.starts_with('{') {
        let st = usize::from(opt);
        let end = matching(r, st)?;
        let inner = r[st + 1..end].trim();
        let text = if inner.starts_with('(') || inner.starts_with("->") {
            format!("^{inner}")
        } else {
            inner.to_string()
        };
        block = Some((opt, norm(&text)));
        r = r[end + 1..].trim_start();
    }
    let ret = r.strip_prefix("->")?.trim();
    if ret.is_empty() {
        return None;
    }
    Some(Parsed {
        tparams,
        params,
        block,
        ret: norm(ret),
    })
}
