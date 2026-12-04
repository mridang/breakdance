//! Files the entries of the Dart dialect back into the dump lists the JSON adapter reads.

use super::super::json::Obj;
use super::context::arr;
use super::entries::{Sig, list, section};
use crate::base::html::Entry;
use serde_json::json;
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
        let mut o = e.sig.obj;
        for m in e.members {
            arr(&mut o, list(m.kind), m.sig.obj);
        }
        if let Some(d) = e.sig.declared {
            o.insert("declaredIn".into(), json!(d.declared_in));
            o.insert("exportedAs".into(), json!(d.exported_as));
        }
        arr(root, sec, o);
    } else {
        arr(root, list(e.kind), e.sig.obj);
    }
}

#[cfg(test)]
#[path = "assemble.test.rs"]
mod tests;
