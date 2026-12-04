//! Files the entries of the Dart dialect back into the dump lists the JSON adapter reads.

use super::super::json::Obj;
use super::context::arr;
use super::entries::{list, section};
use super::render::render;
use super::render_decl::render_decl;
use super::sig::Sig;
use crate::base::html::Entry;
use std::collections::BTreeMap;

/// The annotations and `factory` flag of each member page, by (owner, name).
pub(super) type MemberSource = BTreeMap<(String, String), (Vec<String>, bool)>;

/// Files one entry into `root`: a declaration with its members under its section, a library member
/// under its list, and a member page into `src`, where the first page of a member wins.
pub(super) fn place(root: &mut Obj, e: Entry<Sig>, src: &mut MemberSource) {
    if let Some(m) = e.sig.source {
        src.entry((m.owner, e.name))
            .or_insert((m.annotations, m.factory));
    } else if let Some(sec) = section(e.kind) {
        let mut o = render_decl(&e);
        for m in &e.members {
            arr(&mut o, list(m.kind), render(m));
        }
        arr(root, sec, o);
    } else {
        arr(root, list(e.kind), render(&e));
    }
}

#[cfg(test)]
#[path = "assemble.test.rs"]
mod tests;
