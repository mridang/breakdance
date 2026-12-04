//! Turns a YARD class or module into its namespace symbol, with its docs, supertypes and raw
//! fields.

use super::docs::{clean_doc, deprecation, examples, is_internal, tag_annotations};
use super::merge::Merge;
use super::supertypes::push_unique;
use crate::model::{Kind, Symbol, Visibility};
use crate::ruby::dump::YObj;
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
pub(crate) fn namespace(m: &mut Merge<'_>, id: &str, o: &YObj) {
    let kind = if o.kind.as_deref() == Some("module") {
        Kind::Mixin
    } else {
        Kind::Class
    };
    let doc = o.docstring.clone().unwrap_or_default();
    let s = ns_symbol(&mut m.syms, id, kind);
    s.kind = kind;
    s.docs = s.docs.take().or_else(|| clean_doc(&doc));
    s.internal |= is_internal(&doc, &o.tags);
    s.deprecated = s.deprecated.take().or_else(|| deprecation(false, &o.tags));
    for a in tag_annotations(&o.tags) {
        if !s.annotations.contains(&a) {
            s.annotations.push(a);
        }
    }
    if let Some(e) = examples(&o.tags) {
        s.ext.insert("examples".into(), e);
    }
    if let Some(k) = &o.kind {
        s.ext.insert("kind".into(), json!(k));
    }
    if let Some(sc) = &o.superclass {
        s.ext.insert("superclass".into(), json!(sc));
    }
    if !o.tags.is_empty() {
        s.ext.insert("tags".into(), json!(o.tags));
    }
    if let Some(f) = &o.file {
        s.ext.entry("file".into()).or_insert(json!(f));
    }
    if let Some(l) = o.line {
        s.ext.entry("line".into()).or_insert(json!(l));
    }
    if let Some(sc) = o
        .superclass
        .as_deref()
        .filter(|s| *s != "Object" && !s.is_empty())
    {
        push_unique(&mut s.supertypes, "extends", m.ctx.ty(sc, id));
    }
    for (rel, list) in [
        ("includes", &o.includes),
        ("extends", &o.extends),
        ("prepends", &o.prepends),
    ] {
        for module in list {
            push_unique(&mut s.supertypes, rel, m.ctx.ty(module, id));
        }
    }
}
