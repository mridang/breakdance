//! The attribute page kind: a module or class attribute, with its annotation and value. A property
//! is read as a function by `dialect`, so it never reaches this kind.

use super::model::{Item, PySig};
use crate::base::html::Entry;

/// The attribute item a placed attribute entry becomes.
pub(super) fn item(e: &Entry<PySig>) -> Item {
    Item::Attribute {
        annotation: e.sig.annotation.clone(),
        value: e.sig.value.clone(),
    }
}
