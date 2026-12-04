//! Builds the method and constructor symbols from the merged entries: signatures, visibility, docs
//! and raw fields.

use super::docs::{clean_doc, deprecation, examples, is_internal, tag_annotations};
use super::ext::{rbs_member_ext, yard_method_ext};
use super::filter::vis;
use super::merge::Merge;
use super::signature::build_signature;
use crate::model::{Kind, Symbol, Visibility};
use crate::ruby::dump::Access;
use serde_json::json;

/// Builds one symbol for each merged method, from its YARD entry and its RBS members.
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
        let yv = a.yard.and_then(|y| y.sig.visibility).map(Access::word);
        let rv = a.rbs.first().and_then(|r| r.visibility.as_deref());
        s.visibility = match (yv, rv) {
            (Some(y), r) => {
                if let Some(r) = r
                    && r != y
                {
                    s.ext
                        .insert("visibility_conflict".into(), json!({"yard": y, "rbs": r}));
                }
                vis(Some(y))
            }
            (None, r) => vis(r),
        };
        if s.visibility == Visibility::Unknown && !m.html {
            s.visibility = Visibility::Public;
        }
        let (sig, tps) = build_signature(&m.ctx, &a.owner, id, a.yard, &a.rbs, ctor, &mut m.un);
        s.signature = sig;
        s.type_params = tps;
        let ov: Vec<&String> = a.rbs.iter().flat_map(|mb| mb.overloads.iter()).collect();
        if ov.len() > 1 {
            s.ext.insert("rbs_overloads".into(), json!(ov));
        }
        for mb in &a.rbs {
            rbs_member_ext(&mut s.ext, mb);
        }
        if let Some(y) = a.yard {
            yard_method_ext(&mut s.ext, y);
            let doc = y.docs.clone().unwrap_or_default();
            s.docs = clean_doc(&doc);
            s.internal = is_internal(&doc, &y.sig.tags);
            s.deprecated = deprecation(y.sig.deprecated, &y.sig.tags);
            s.annotations = tag_annotations(&y.sig.tags);
            if let Some(e) = examples(&y.sig.tags) {
                s.ext.insert("examples".into(), e);
            }
            if let Some(f) = &y.sig.file {
                s.ext.insert("file".into(), json!(f));
            }
            if let Some(l) = y.sig.line {
                s.ext.insert("line".into(), json!(l));
            }
        }
        if s.deprecated.is_none() && a.rbs.iter().any(|mb| mb.deprecated) {
            s.deprecated = deprecation(true, &[]);
        }
        m.syms.insert(id.clone(), s);
    }
}
