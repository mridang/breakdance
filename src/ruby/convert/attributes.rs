//! Builds the property symbols from the merged attributes: modifiers, visibility, type, docs and
//! raw fields.

use super::docs::{clean_doc, deprecation, is_internal};
use super::ext::{put, rbs_member_ext, yard_method_ext};
use super::filter::vis;
use super::merge::Merge;
use super::yard::yard_type_of;
use crate::model::{Kind, Symbol};
use crate::ruby::dump::Access;
use serde_json::json;

/// Builds one property symbol for each merged attribute, from its accessors and RBS members.
pub(crate) fn attributes(m: &mut Merge<'_>) {
    for (id, a) in &m.aacc {
        let mut s = Symbol::new(id, Kind::Property, &a.name);
        s.parent = Some(a.owner.clone());
        if a.stat {
            s.modifiers.push("static".into());
        }
        if a.read && !a.write {
            s.modifiers.push("readonly".into());
        } else if a.write && !a.read {
            s.modifiers.push("writeonly".into());
        }
        let yv = a
            .methods
            .iter()
            .find_map(|mt| mt.sig.visibility)
            .map(Access::word);
        let rv = a.rbs.iter().find_map(|mb| mb.visibility.as_deref());
        s.visibility = vis(yv.or(rv).or(Some("public")));
        let reader = a.methods.iter().find(|mt| !mt.name.ends_with('='));
        let writer = a.methods.iter().find(|mt| mt.name.ends_with('='));
        let ty = a
            .rbs
            .iter()
            .find_map(|mb| mb.ty.clone())
            .or_else(|| reader.and_then(|mt| yard_type_of(&mt.sig.tags, "return", None)))
            .or_else(|| writer.and_then(|mt| yard_type_of(&mt.sig.tags, "param", None)));
        s.ty = ty.map(|t| m.ctx.ty(&t, &a.owner));
        for (k, v) in &a.extra {
            put(&mut s.ext, k, v.clone());
        }
        for mb in &a.rbs {
            rbs_member_ext(&mut s.ext, mb);
        }
        for mt in &a.methods {
            yard_method_ext(&mut s.ext, mt);
        }
        for mt in reader.into_iter().chain(writer) {
            let doc = mt.docs.clone().unwrap_or_default();
            s.docs = s.docs.take().or_else(|| clean_doc(&doc));
            s.internal |= is_internal(&doc, &mt.sig.tags);
            s.deprecated = s
                .deprecated
                .take()
                .or_else(|| deprecation(mt.sig.deprecated, &mt.sig.tags));
            if let (Some(f), false) = (&mt.sig.file, s.ext.contains_key("file")) {
                s.ext.insert("file".into(), json!(f));
            }
        }
        if a.rbs.iter().any(|mb| mb.deprecated) && s.deprecated.is_none() {
            s.deprecated = deprecation(true, &[]);
        }
        m.syms.insert(id.clone(), s);
    }
}
