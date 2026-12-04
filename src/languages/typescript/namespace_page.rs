//! The namespace and module page reader: a namespace or module has only its own page entry.

use super::declaration::Declaration;
use super::model::{PageHeader, TsSig};
use super::node::Element;
use crate::base::html::Entry;

/// The entry of a namespace or module page, named `kind` (`namespace` or `module`).
pub(crate) fn entries(root: Element, p: &PageHeader, kind: &'static str) -> Vec<Entry<TsSig>> {
    vec![Declaration(root).page_entry(p, kind)]
}
