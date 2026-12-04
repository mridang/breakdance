//! The facts of an entry that a symbol is built from: its annotations, docs, deprecation and
//! initializer, and the kind a declaration is dumped as.

use crate::base::html::Entry;
use crate::languages::dart::package::Sig;

/// What a symbol reads from the entry it is built from.
pub(super) struct Facts {
    pub(super) annotations: Vec<String>,
    pub(super) doc: Option<String>,
    pub(super) deprecated: bool,
    pub(super) initializer: Option<String>,
    pub(super) decl_kind: Option<&'static str>,
}

impl Facts {
    /// What a member, a typedef or a library entry says: its labels are its annotations.
    pub(super) fn member(e: &Entry<Sig>) -> Self {
        Self {
            annotations: e.labels.clone(),
            doc: e.docs.clone(),
            deprecated: e.sig.deprecated,
            initializer: e.sig.init.clone(),
            decl_kind: None,
        }
    }

    /// What a declaration says. Its labels are modifiers, not annotations, and it is dumped under
    /// its kind.
    pub(super) fn declaration(e: &Entry<Sig>) -> Self {
        Self {
            annotations: vec![],
            doc: e.docs.clone(),
            deprecated: e.sig.deprecated,
            initializer: None,
            decl_kind: Some(e.sig.kind.name()),
        }
    }

    /// What a stub declaration says: a class with no docs.
    pub(super) fn stub() -> Self {
        Self {
            annotations: vec![],
            doc: None,
            deprecated: false,
            initializer: None,
            decl_kind: Some("class"),
        }
    }
}
