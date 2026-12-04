//! The function page kind: a function, method, constructor or property, with its parameters and
//! return type. The implicit receiver of a method and the return type of a property are put in
//! place by `dialect` before this kind reads them.

use super::model::{Item, PySig};
use crate::base::html::Entry;

/// The function item a placed function entry becomes.
pub(super) fn item(e: &Entry<PySig>) -> Item {
    Item::Function {
        parameters: e.sig.params.clone(),
        returns: e.sig.returns.clone(),
    }
}
