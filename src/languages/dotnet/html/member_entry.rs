//! A member as a type page yields it: under a uid heading, or an enum case row with no uid.

use super::sig::{Item, Sig};
use crate::base::html::Entry;

/// One member of a type page, with its kind and its declaration text.
pub(crate) struct MemberEntry {
    pub(crate) uid: Option<String>,
    pub(crate) kind: &'static str,
    pub(crate) decl: String,
}

impl MemberEntry {
    /// A member under a heading with a uid; its declaration comes later on the page.
    pub(crate) fn heading(uid: &str, kind: &'static str) -> Self {
        Self {
            uid: Some(uid.to_string()),
            kind,
            decl: String::new(),
        }
    }

    /// An enum case row, a field named by its declaration text.
    pub(crate) fn case(decl: String) -> Self {
        Self {
            uid: None,
            kind: "field",
            decl,
        }
    }

    /// The member as an entry, named by its uid or, for an enum case, by its declaration.
    pub(crate) fn into_item(self) -> Item {
        let path = self.uid.clone().unwrap_or_else(|| self.decl.clone());
        let sig = Sig {
            uid: self.uid,
            decl: self.decl,
            ..Default::default()
        };
        let mut e = Entry::new(self.kind, path, vec![], sig);
        e.docs = Some(String::new());
        e
    }
}
