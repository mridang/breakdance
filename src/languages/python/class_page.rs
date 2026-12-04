//! The class page kind: a class, with the bases it names as written. Its members are read by the
//! page layout, nested under it.

use super::model::{Item, PySig};
use crate::base::html::Entry;

/// The class item a placed class entry becomes.
pub(super) fn item(e: &Entry<PySig>) -> Item {
    Item::Class {
        bases: e.bases.clone(),
    }
}
