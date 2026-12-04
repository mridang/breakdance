//! Merges the getter and setter of one member into a single property entry.

use super::object::Object;
use super::sig_text::SigText;
use super::signature_entry::SignatureEntry;
use super::signature_slot::SignatureSlot;
use super::ts_sig::TsSig;
use crate::base::html::Entry;
use crate::model::Visibility;

/// The `get` and `set` signatures of one member.
pub(crate) struct AccessorPair(Vec<SignatureEntry>);

impl AccessorPair {
    pub(crate) fn new(entries: Vec<SignatureEntry>) -> Self {
        Self(entries)
    }

    fn position(&self, kind: &str) -> Option<usize> {
        self.0.iter().position(|s| s.kind.as_deref() == Some(kind))
    }

    /// One property for the member's `get` and `set` signatures. Its type is the getter's return
    /// type, or the setter's parameter type; without a setter it is readonly. Its doc comment,
    /// location and notes come from the getter, else the setter.
    pub(crate) fn property(
        self,
        name: &str,
        base: String,
        parent: Option<String>,
        (visibility, mut modifiers): (Visibility, Vec<String>),
    ) -> Option<Entry<TsSig>> {
        let (get, set) = (
            self.position(SignatureSlot::GET),
            self.position(SignatureSlot::SET),
        );
        let ty = get
            .and_then(|i| self.0[i].sig.ty.clone())
            .or_else(|| set.and_then(|i| self.0[i].sig.params.as_ref()?.first()?.ty.clone()));
        let accessor = match (get.is_some(), set.is_some()) {
            (true, true) => "get/set",
            (true, false) => "get",
            _ => "set",
        };
        if set.is_none() && !modifiers.iter().any(|m| m == "readonly") {
            modifiers.push("readonly".into());
        }
        let mut src = self.0.into_iter().nth(get.or(set)?)?;
        src.sig = SigText {
            ty,
            ..Default::default()
        };
        let mut e = Object::signature("property", name, base, src);
        e.sig.place(parent, visibility, modifiers);
        e.sig.accessor = Some(accessor);
        Some(e)
    }
}
