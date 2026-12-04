//! Builds properties, accessors, enum cases and index signatures from object entries.

use super::base::{extra, slot};
use super::*;

impl HtmlCtx {
    /// A property, or an accessor pair merged into one, which carries `accessor` in its extras.
    pub(crate) fn property(&mut self, e: &Entry<TsSig>, scope: &[String]) {
        let slot = slot(e);
        let mut modifiers = slot.modifiers.clone();
        if e.sig.sig.optional && !modifiers.iter().any(|m| m == "optional") {
            modifiers.push("optional".into());
        }
        let id = self.unique(slot.base.clone());
        let mut s = Symbol::new(id, Kind::Property, slot.name.clone());
        s.parent = slot.parent.clone();
        s.visibility = slot.visibility;
        s.modifiers = modifiers;
        s.ty = e.sig.sig.ty.as_deref().map(|t| type_ref(t, scope));
        s.value = e.sig.sig.value.clone();
        if let Some(accessor) = extra::<String>(e, "accessor") {
            s.ext.insert("accessor".into(), json!(accessor));
        }
        self.decorate(&mut s, e);
        self.out.push(s);
    }

    pub(crate) fn enum_member(&mut self, e: &Entry<TsSig>) {
        let id = self.unique(e.path.clone());
        let mut s = Symbol::new(id, Kind::EnumCase, e.name.clone());
        s.visibility = Visibility::Public;
        s.parent = slot(e).parent;
        s.value = e.sig.sig.ty.clone();
        self.decorate(&mut s, e);
        self.out.push(s);
    }

    pub(crate) fn index_signature(&mut self, e: &Entry<TsSig>, scope: &[String]) {
        let id = self.unique(e.path.clone());
        let mut s = Symbol::new(id, Kind::Other, e.name.clone());
        s.parent = slot(e).parent;
        s.ty = e.sig.sig.ty.as_deref().map(|t| type_ref(t, scope));
        s.ext.insert("ts_kind".into(), json!("index_signature"));
        self.out.push(s);
    }
}
