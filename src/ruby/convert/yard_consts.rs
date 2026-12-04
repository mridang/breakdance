//! Reads the constant and attribute members of a YARD object into the merge.

use super::docs::clean_doc;
use super::ext::put;
use super::filter::vis;
use super::merge::{AAcc, Merge, sep};
use crate::base::html::Entry;
use crate::model::{Kind, Symbol};
use crate::ruby::dump::{RbSig, Scope};
use serde_json::json;

/// The members of `o` whose kind is `kind`.
pub(crate) fn members<'a>(
    o: &'a Entry<RbSig>,
    kind: &'static str,
) -> impl Iterator<Item = &'a Entry<RbSig>> {
    o.members.iter().filter(move |e| e.kind == kind)
}

/// Adds the constants of `o` as public constant symbols under `id`.
pub(crate) fn constants(m: &mut Merge<'_>, id: &str, o: &Entry<RbSig>) {
    for c in members(o, "constant") {
        let cid = format!("{id}::{}", c.name);
        let mut cs = Symbol::new(&cid, Kind::Constant, &c.name);
        let word = c.sig.visibility.map(|v| v.word());
        cs.visibility = vis(word);
        if let Some(v) = word {
            cs.ext.insert("visibility".into(), json!(v));
        }
        cs.value = c.sig.value.clone();
        let cd = c.docs.clone().unwrap_or_default();
        cs.docs = clean_doc(&cd);
        cs.internal = cd.contains(":nodoc:");
        m.syms.insert(cid, cs);
    }
}

/// Records the attributes of `o` as pending property entries under `id`.
pub(crate) fn attributes<'a>(m: &mut Merge<'a>, id: &str, o: &'a Entry<RbSig>) {
    for a in members(o, "attribute") {
        let stat = a.sig.scope == Scope::Class;
        let key = format!("{id}{}{}", sep(stat), a.name);
        let e: &mut AAcc<'a> = m.aacc.entry(key).or_default();
        e.owner = id.to_string();
        e.name = a.name.clone();
        e.stat = stat;
        e.read |= a.sig.read;
        e.write |= a.sig.write;
        put(&mut e.extra, "scope", json!(a.sig.scope.word()));
        if a.sig.read {
            put(&mut e.extra, "read", json!(true));
        }
        if a.sig.write {
            put(&mut e.extra, "write", json!(true));
        }
    }
}
