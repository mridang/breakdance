//! Builds the property symbols from the merged attributes: modifiers, visibility, type, docs and
//! raw fields.

use super::docs::{clean_doc, deprecation, is_internal};
use super::ext::{Ext, yard_method_ext};
use super::filter::vis;
use super::merge::Merge;
use super::yard::yard_type_of;
use crate::languages::ruby::dump::Access;
use crate::model::{Kind, Symbol};

/// Builds one property symbol for each merged attribute, from its accessors.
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
        s.visibility = vis(yv.or(Some("public")));
        let reader = a.methods.iter().find(|mt| !mt.name.ends_with('='));
        let writer = a.methods.iter().find(|mt| mt.name.ends_with('='));
        let ty = reader
            .and_then(|mt| yard_type_of(&mt.sig.tags, "return", None))
            .or_else(|| writer.and_then(|mt| yard_type_of(&mt.sig.tags, "param", None)));
        s.ty = ty.map(|t| m.ctx.ty(&t, &a.owner));
        {
            let mut ext = Ext::new(&mut s.ext);
            if let Some(scope) = a.fields.scope {
                ext.add_text("scope", scope.word());
            }
            if a.fields.read {
                ext.add_flag("read");
            }
            if a.fields.write {
                ext.add_flag("write");
            }
            for mt in &a.methods {
                yard_method_ext(&mut ext, mt);
            }
        }
        for mt in reader.into_iter().chain(writer) {
            let doc = mt.docs.clone().unwrap_or_default();
            s.docs = s.docs.take().or_else(|| clean_doc(&doc));
            s.internal |= is_internal(&doc, &mt.sig.tags);
            s.deprecated = s
                .deprecated
                .take()
                .or_else(|| deprecation(mt.sig.deprecated, &mt.sig.tags));
            if let Some(f) = &mt.sig.file {
                Ext::new(&mut s.ext).keep_text("file", f);
            }
        }
        m.syms.insert(id.clone(), s);
    }
}
