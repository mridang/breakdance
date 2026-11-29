//! Merges one input's YARD objects and RBS declarations into a snapshot, one phase at a time.

use super::aliases::aliases;
use super::attributes::attributes;
use super::finish::finish;
use super::merge::Merge;
use super::methods::methods;
use super::prepare::prepare;
use super::propagate::propagate;
use super::rbs_decl::rbs_decl;
use super::yard_members::yard_object;
use crate::model::{Snapshot, Unresolved};
use crate::ruby::dump::Input;
use anyhow::Result;

/// Merges the YARD objects and RBS declarations of `inp` into a snapshot whose source is `tool`.
/// `notes` are the facts the input carries about itself, kept as unresolved entries.
pub(crate) fn snapshot_from(inp: Input, tool: String, notes: Vec<Unresolved>) -> Result<Snapshot> {
    let yard_version = inp.yard_version.clone();
    let format_version = inp.format_version.as_ref().map(|v| v.to_string());
    let html = inp.html;
    let prepared = prepare(&inp, notes);
    let mut m = Merge::new(prepared.ctx, html, prepared.un);
    for o in prepared.yards {
        yard_object(&mut m, o);
    }
    for d in prepared.rdecls {
        rbs_decl(&mut m, d);
    }
    methods(&mut m);
    attributes(&mut m);
    aliases(&mut m);
    propagate(&mut m);
    Ok(finish(m, prepared.root, tool, yard_version, format_version))
}
