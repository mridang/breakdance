//! Builds the method and constructor symbols from the merged entries: signatures, visibility, docs
//! and raw fields.

use super::docs::{clean_doc, deprecation, is_internal, tag_annotations};
use super::ext::{Ext, yard_method_ext};
use super::filter::vis;
use super::merge::Merge;
use super::signature::build_signature;
use crate::languages::ruby::dump::Access;
use crate::model::{Kind, Symbol, Visibility};

/// Builds one symbol for each merged method, from its YARD entry.
pub(crate) fn methods(m: &mut Merge<'_>) {
    for (id, a) in &m.macc {
        let ctor = a.name == "initialize" && !a.stat;
        let kind = if ctor {
            Kind::Constructor
        } else {
            Kind::Method
        };
        let mut s = Symbol::new(id, kind, &a.name);
        s.parent = Some(a.owner.clone());
        if a.stat {
            s.modifiers.push("static".into());
        }
        s.visibility = vis(a.yard.and_then(|y| y.sig.visibility).map(Access::word));
        if s.visibility == Visibility::Unknown && !m.html {
            s.visibility = Visibility::Public;
        }
        s.signature = build_signature(&m.ctx, &a.owner, a.yard, ctor);
        if let Some(y) = a.yard {
            let mut ext = Ext::new(&mut s.ext);
            yard_method_ext(&mut ext, y);
            ext.set_examples(&y.sig.tags);
            if let Some(f) = &y.sig.file {
                ext.set_text("file", f);
            }
            if let Some(l) = y.sig.line {
                ext.set_number("line", l);
            }
            let doc = y.docs.clone().unwrap_or_default();
            s.docs = clean_doc(&doc);
            s.internal = is_internal(&doc, &y.sig.tags);
            s.deprecated = deprecation(y.sig.deprecated, &y.sig.tags);
            s.annotations = tag_annotations(&y.sig.tags);
        }
        m.syms.insert(id.clone(), s);
    }
}
