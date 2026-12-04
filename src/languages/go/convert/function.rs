//! Converts a package-level function from a dump into a function symbol.

use super::context::{ConvertContext, tparam_names};
use super::ext::Facts;
use super::signature::fill_signature;
use super::symbol::{base, type_params, vis};
use crate::languages::go::dump::FuncSpec;
use crate::model::*;

/// Adds a function symbol, with its type parameters and signature, to the output.
pub fn adapt_function(cx: &ConvertContext<'_>, pid: &str, f: &FuncSpec, out: &mut Vec<Symbol>) {
    let id = format!("{pid}.{}", f.name);
    let mut s = base(
        &id,
        Kind::Function,
        &f.name,
        Some(pid),
        &f.doc,
        &f.deprecated,
    );
    s.visibility = vis(&f.visibility);
    s.keep("visibility", &f.visibility);
    let fcx = cx.with_tparams(tparam_names(&f.sig.type_params));
    s.type_params = type_params(&fcx, &f.sig.type_params);
    fill_signature(&fcx, &mut s, &f.sig);
    out.push(s);
}
