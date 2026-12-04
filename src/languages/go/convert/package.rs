//! Converts one package from a dump into its package symbol and the symbols it contains.

use super::context::ConvertContext;
use super::ext::Facts;
use super::function::adapt_function;
use super::symbol::{base, vis};
use super::types::adapt_type;
use super::value::adapt_value;
use crate::languages::go::dump::{Dump, PackageSpec};
use crate::model::*;

/// Adds the package symbol, then its types, functions and values, to the output.
pub fn adapt_package(
    cx: &ConvertContext<'_>,
    dump: &Dump,
    p: &PackageSpec,
    out: &mut Vec<Symbol>,
    unresolved: &mut Vec<Unresolved>,
) {
    let pid = p.import_path.clone();
    let mut ps = base(&pid, Kind::Package, &p.name, None, &p.doc, "");
    ps.text("goos", &dump.goos);
    ps.text("goarch", &dump.goarch);
    ps.text("tags", &dump.tags);
    ps.visibility = vis(&p.visibility);
    ps.keep("visibility", &p.visibility);
    out.push(ps);
    for t in &p.types {
        adapt_type(cx, &pid, t, out, unresolved);
    }
    for f in &p.funcs {
        adapt_function(cx, &pid, f, out);
    }
    for v in &p.values {
        adapt_value(cx, &pid, v, out, unresolved);
    }
}
