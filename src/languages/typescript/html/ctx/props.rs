//! Builds properties, accessors, enum cases and index signatures from object entries.

use super::HtmlCtx;
use crate::base::html::Entry;
use crate::languages::typescript::html::ext::Ext;
use crate::languages::typescript::html::scope::Scope;
use crate::languages::typescript::html::slot::Slot;
use crate::languages::typescript::html::ts_sig::TsSig;
use crate::model::*;

impl HtmlCtx {
    /// A property, or an accessor pair merged into one, which carries `accessor`.
    pub(crate) fn property(&mut self, e: &Entry<TsSig>, scope: &Scope) {
        let slot = Slot::of(e);
        let mut modifiers = slot.modifiers.clone();
        if e.sig.sig.optional && !modifiers.iter().any(|m| m == "optional") {
            modifiers.push("optional".into());
        }
        let id = self.unique(slot.base.clone());
        let mut s = Symbol::new(id, Kind::Property, slot.name.clone());
        s.parent = slot.parent.clone();
        s.visibility = slot.visibility;
        s.modifiers = modifiers;
        s.ty = e.sig.sig.ty.as_deref().map(|t| scope.type_ref(t));
        s.value = e.sig.sig.value.clone();
        if let Some(accessor) = e.sig.accessor {
            Ext::Text("accessor", accessor.to_string()).apply(&mut s);
        }
        self.decorate(&mut s, e);
        self.out.push(s);
    }

    pub(crate) fn enum_member(&mut self, e: &Entry<TsSig>) {
        let id = self.unique(e.path.clone());
        let mut s = Symbol::new(id, Kind::EnumCase, e.name.clone());
        s.visibility = Visibility::Public;
        s.parent = Slot::of(e).parent;
        s.value = e.sig.sig.ty.clone();
        self.decorate(&mut s, e);
        self.out.push(s);
    }

    pub(crate) fn index_signature(&mut self, e: &Entry<TsSig>, scope: &Scope) {
        let id = self.unique(e.path.clone());
        let mut s = Symbol::new(id, Kind::Other, e.name.clone());
        s.parent = Slot::of(e).parent;
        s.ty = e.sig.sig.ty.as_deref().map(|t| scope.type_ref(t));
        Ext::Text("ts_kind", "index_signature".into()).apply(&mut s);
        self.out.push(s);
    }
}
