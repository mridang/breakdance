//! Prepares one conversion: keeps the YARD objects that are not noise, and builds the type context
//! and the package root from them.

use super::context::Ctx;
use super::filter::noisy;
use crate::base::html::Entry;
use crate::languages::ruby::dump::{Input, RbSig};
use crate::languages::ruby::text::strip_abs;
use crate::model::Unresolved;
use std::collections::BTreeSet;

/// The inputs kept for the merge, with the type context and the package root built from them.
pub(crate) struct Prepared<'a> {
    pub(crate) yards: Vec<&'a Entry<RbSig>>,
    pub(crate) ctx: Ctx,
    pub(crate) root: Option<String>,
    pub(crate) un: Vec<Unresolved>,
}

/// Prepares the merge of `inp`, starting from the notes `notes` the input carries about itself.
pub(crate) fn prepare(inp: &Input, notes: Vec<Unresolved>) -> Prepared<'_> {
    let yards: Vec<&Entry<RbSig>> = inp
        .yard
        .iter()
        .filter(|o| !o.path.is_empty() && !noisy(o.sig.file.as_deref().unwrap_or(""), &o.path))
        .collect();
    let known: BTreeSet<String> = yards
        .iter()
        .map(|o| strip_abs(&o.path).to_string())
        .collect();
    let roots: BTreeSet<&str> = known.iter().filter_map(|k| k.split("::").next()).collect();
    let root = (roots.len() == 1).then(|| roots.iter().next().unwrap().to_string());
    let ctx = Ctx {
        known,
        root: root.clone(),
    };
    Prepared {
        yards,
        ctx,
        root,
        un: notes,
    }
}
