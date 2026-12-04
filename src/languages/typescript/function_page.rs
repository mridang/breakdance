//! The function page reader: one entry per overload, placed under the page's owner, or the page's
//! own entry when the page lists no overload.

use super::declaration::Declaration;
use super::model::{PageHeader, TsSig, place, signature_entry};
use super::node::Element;
use crate::base::html::Entry;
use crate::model::Visibility;

/// The entries of a function page.
pub(crate) fn entries(root: Element, p: &PageHeader) -> Vec<Entry<TsSig>> {
    let decl = Declaration(root);
    let overloads: Vec<Entry<TsSig>> = decl
        .overloads()
        .iter()
        .map(|slot| {
            place(
                signature_entry("function", &p.name, p.id.clone(), slot.read()),
                p.parent(),
                Visibility::Public,
                vec![],
            )
        })
        .collect();
    if overloads.is_empty() {
        vec![decl.page_entry(p, "function")]
    } else {
        overloads
    }
}
