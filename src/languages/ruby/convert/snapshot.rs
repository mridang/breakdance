//! Merges one input's YARD objects into a snapshot, one phase at a time.

use super::aliases::aliases;
use super::attributes::attributes;
use super::finish::finish;
use super::merge::Merge;
use super::methods::methods;
use super::prepare::prepare;
use super::propagate::propagate;
use super::yard_members::yard_object;
use crate::languages::ruby::dump::Input;
use crate::model::{Snapshot, Unresolved};
use anyhow::Result;

/// Merges the YARD objects of `inp` into a snapshot whose source is `tool`. `notes` are the facts
/// the input carries about itself, kept as unresolved entries.
pub(crate) fn snapshot_from(inp: Input, tool: String, notes: Vec<Unresolved>) -> Result<Snapshot> {
    let yard_version = inp.yard_version.clone();
    let format_version = inp.format_version.clone();
    let html = inp.html;
    let prepared = prepare(&inp, notes);
    let mut m = Merge::new(prepared.ctx, html, prepared.un);
    for o in prepared.yards {
        yard_object(&mut m, o);
    }
    methods(&mut m);
    attributes(&mut m);
    aliases(&mut m);
    propagate(&mut m);
    Ok(finish(m, prepared.root, tool, yard_version, format_version))
}
