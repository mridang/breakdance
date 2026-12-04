//! Turns a YARD class or module into its namespace symbol, with its docs, supertypes and raw
//! fields.

use super::docs::{clean_doc, deprecation, examples, is_internal, tag_annotations};
use super::merge::Merge;
use super::supertypes::push_unique;
use crate::base::html::Entry;
use crate::model::{Kind, Symbol, Visibility};
use crate::ruby::dump::RbSig;
use serde_json::json;
use std::collections::BTreeMap;

/// Adds or updates the public namespace symbol `id` of kind `kind`, and returns it.
pub(crate) fn ns_symbol<'a>(
    syms: &'a mut BTreeMap<String, Symbol>,
    id: &str,
    kind: Kind,
) -> &'a mut Symbol {
    let name = id.rsplit("::").next().unwrap_or(id).to_string();
    let s = syms
        .entry(id.to_string())
        .or_insert_with(|| Symbol::new(id, kind, name));
    s.visibility = Visibility::Public;
    s
}

/// Reads one YARD class or module, `o`, into its namespace symbol `id`: docs, tags, file, and
/// supertypes.
pub(crate) fn namespace(m: &mut Merge<'_>, id: &str, o: &Entry<RbSig>) {
    let kind = if o.kind == "module" {
        Kind::Mixin
    } else {
        Kind::Class
    };
    let doc = o.docs.clone().unwrap_or_default();
    let s = ns_symbol(&mut m.syms, id, kind);
    s.kind = kind;
    s.docs = s.docs.take().or_else(|| clean_doc(&doc));
    s.internal |= is_internal(&doc, &o.sig.tags);
    s.deprecated = s
        .deprecated
        .take()
        .or_else(|| deprecation(false, &o.sig.tags));
    for a in tag_annotations(&o.sig.tags) {
        if !s.annotations.contains(&a) {
            s.annotations.push(a);
        }
    }
    if let Some(e) = examples(&o.sig.tags) {
        s.ext.insert("examples".into(), e);
    }
    let (superclass, includes) = o.bases.split_at(usize::from(o.sig.inherits));
    s.ext.insert("kind".into(), json!(o.kind));
    if let Some(sc) = superclass.first() {
        s.ext.insert("superclass".into(), json!(sc));
    }
    if !o.sig.tags.is_empty() {
        s.ext.insert("tags".into(), json!(o.sig.tags));
    }
    if let Some(f) = &o.sig.file {
        s.ext.entry("file".into()).or_insert(json!(f));
    }
    if let Some(l) = o.sig.line {
        s.ext.entry("line".into()).or_insert(json!(l));
    }
    if let Some(sc) = superclass
        .first()
        .filter(|s| *s != "Object" && !s.is_empty())
    {
        push_unique(&mut s.supertypes, "extends", m.ctx.ty(sc, id));
    }
    for (rel, list) in [("includes", includes), ("extends", &o.sig.extends[..])] {
        for module in list {
            push_unique(&mut s.supertypes, rel, m.ctx.ty(module, id));
        }
    }
}
