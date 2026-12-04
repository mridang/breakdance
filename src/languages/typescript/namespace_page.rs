//! The namespace and module page reader: a namespace or module has only its own page entry.

use super::declaration::Declaration;
use super::model::{PageHeader, TsSig};
use crate::base::html::{Entry, Node};

/// The entry of a namespace or module page, named `kind` (`namespace` or `module`).
pub(crate) fn entries(root: Node, p: &PageHeader, kind: &'static str) -> Vec<Entry<TsSig>> {
    vec![Declaration(root).page_entry(p, kind)]
}
