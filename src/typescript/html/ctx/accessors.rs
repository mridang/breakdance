//! Builds properties and accessors from HTML member entries.

use super::*;

impl HtmlCtx {
    pub(crate) fn property(&mut self, slot: Slot, entry: &Entry, scope: &[String]) {
        let mut modifiers = slot.modifiers.clone();
        if entry.sig.optional && !modifiers.iter().any(|m| m == "optional") {
            modifiers.push("optional".into());
        }
        let id = self.unique(slot.base.clone());
        let mut s = Symbol::new(id, Kind::Property, slot.name.clone());
        s.parent = slot.parent.clone();
        s.visibility = slot.visibility;
        s.modifiers = modifiers;
        s.ty = entry.sig.ty.as_deref().map(|t| type_ref(t, scope));
        s.value = entry.sig.value.clone();
        self.decorate(&mut s, entry);
        self.out.push(s);
    }

    pub(crate) fn accessor(&mut self, slot: Slot, entries: &[Entry], scope: &[String]) {
        let get = entries.iter().find(|e| e.kind.as_deref() == Some(K_GET));
        let set = entries.iter().find(|e| e.kind.as_deref() == Some(K_SET));
        let Some(src) = get.or(set) else {
            return;
        };
        let ty = get
            .and_then(|g| g.sig.ty.clone())
            .or_else(|| set.and_then(|s| s.sig.params.as_ref()?.first()?.ty.clone()));
        let mut modifiers = slot.modifiers.clone();
        if set.is_none() && !modifiers.iter().any(|m| m == "readonly") {
            modifiers.push("readonly".into());
        }
        let accessor = match (get.is_some(), set.is_some()) {
            (true, true) => "get/set",
            (true, false) => "get",
            _ => "set",
        };
        let id = self.unique(slot.base.clone());
        let mut s = Symbol::new(id, Kind::Property, slot.name.clone());
        s.parent = slot.parent.clone();
        s.visibility = slot.visibility;
        s.modifiers = modifiers;
        s.ty = ty.as_deref().map(|t| type_ref(t, scope));
        s.ext.insert("accessor".into(), json!(accessor));
        self.decorate(&mut s, src);
        self.out.push(s);
    }
}
