//! Where an entry goes: its name, id base, owner, visibility and modifiers.

use super::ts_sig::TsSig;
use crate::base::html::Entry;
use crate::model::Visibility;

/// The placement of one entry, read from the entry's path and TypeScript data.
pub(crate) struct Slot {
    pub(crate) name: String,
    pub(crate) base: String,
    pub(crate) parent: Option<String>,
    pub(crate) visibility: Visibility,
    pub(crate) modifiers: Vec<String>,
}

impl Slot {
    /// The placement of an entry; a visibility the entry does not carry is public.
    pub(crate) fn of(e: &Entry<TsSig>) -> Self {
        Self {
            name: e.name.clone(),
            base: e.path.clone(),
            parent: e.sig.parent.clone(),
            visibility: e.sig.visibility.unwrap_or(Visibility::Public),
            modifiers: e.sig.modifiers.clone(),
        }
    }
}
