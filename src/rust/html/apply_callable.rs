//! Writes a parsed callable into a symbol: its signature, its kind, its modifiers and receiver.

use super::callable::Callable;
use super::extras::Extras;
use super::scope::Scope;
use crate::model::{Kind, Signature, Symbol};

impl Callable {
    /// Sets the signature, the kind (`Method` with a receiver, else `Function`), the modifiers and
    /// the receiver.
    pub(crate) fn apply(&self, sym: &mut Symbol, extras: &mut Extras, sc: &Scope<'_>) {
        let (receiver, params) = self.params.lower(sc);
        sym.kind = if receiver.is_some() {
            Kind::Method
        } else {
            Kind::Function
        };
        sym.signature = Some(Signature {
            params,
            returns: self.ret.as_deref().map(|r| sc.type_ref(r)),
            throws: vec![],
        });
        sym.modifiers.extend(self.modifiers.iter().cloned());
        extras.self_param = receiver;
    }
}
