//! Prepares one conversion: keeps the YARD objects and RBS declarations that are not noise, notes
//! RBS parse errors, and builds the type context.

use super::context::Ctx;
use super::filter::noisy;
use super::rbs_tparams::split_tparam;
use crate::model::Unresolved;
use crate::ruby::dump::{Input, RDecl, YObj};
use crate::ruby::text::strip_abs;
use std::collections::{BTreeMap, BTreeSet};

/// The inputs kept for the merge, with the type context and the package root built from them.
pub(crate) struct Prepared<'a> {
    pub(crate) yards: Vec<&'a YObj>,
    pub(crate) rdecls: Vec<&'a RDecl>,
    pub(crate) ctx: Ctx,
    pub(crate) root: Option<String>,
    pub(crate) un: Vec<Unresolved>,
}

/// Prepares the merge of `inp`, starting from the notes `notes` the input carries about itself.
pub(crate) fn prepare(inp: &Input, notes: Vec<Unresolved>) -> Prepared<'_> {
    let mut un = notes;
    let yards: Vec<&YObj> = inp
        .yard
        .iter()
        .filter(|o| {
            o.path.is_some()
                && !noisy(
                    o.file.as_deref().unwrap_or(""),
                    o.path.as_deref().unwrap_or(""),
                )
        })
        .collect();
    let mut rdecls: Vec<&RDecl> = vec![];
    for d in &inp.rbs {
        if let Some(e) = &d.error {
            un.push(Unresolved {
                symbol: None,
                reason: format!(
                    "RBS parse error in {}: {e}",
                    d.file.as_deref().unwrap_or("?")
                ),
            });
        } else if d.name.is_some()
            && !noisy(
                d.file.as_deref().unwrap_or(""),
                d.name.as_deref().unwrap_or(""),
            )
        {
            rdecls.push(d);
        }
    }
    let mut known = BTreeSet::new();
    for o in &yards {
        known.insert(strip_abs(o.path.as_deref().unwrap()).to_string());
    }
    for d in &rdecls {
        if matches!(
            d.kind.as_deref(),
            Some("class" | "module" | "interface" | "type_alias")
        ) {
            known.insert(strip_abs(d.name.as_deref().unwrap()).to_string());
        }
    }
    let roots: BTreeSet<&str> = known.iter().filter_map(|k| k.split("::").next()).collect();
    let root = (roots.len() == 1).then(|| roots.iter().next().unwrap().to_string());
    let mut class_tparams: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for d in &rdecls {
        if !d.type_params.is_empty() {
            let names: Vec<String> = d.type_params.iter().map(|p| split_tparam(p).1).collect();
            class_tparams.insert(strip_abs(d.name.as_deref().unwrap()).to_string(), names);
        }
    }
    let ctx = Ctx {
        known,
        root: root.clone(),
        class_tparams,
    };
    Prepared {
        yards,
        rdecls,
        ctx,
        root,
        un,
    }
}
