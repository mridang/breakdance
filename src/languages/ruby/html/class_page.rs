//! One YARD class or module page, read into one entry: its members, overview, tags, superclass and
//! mixins.

use super::element::Element;
use super::page_body::PageBody;
use super::page_kind::PageKind;
use crate::base::html::Entry;
use crate::languages::ruby::dump::RbSig;

/// A class or module page: its kind, its name and the body that lists its members.
pub(crate) struct ClassPage<'a> {
    kind: PageKind,
    name: String,
    body: PageBody<'a>,
}

impl<'a> ClassPage<'a> {
    const SUPERCLASS: &'static str = "Inherits:";
    const FILE: &'static str = "Defined in:";
    const EXTENDS: &'static str = "Extends:";
    const INCLUDES: &'static str = "Includes:";

    /// A page of the class or module `name`, whose content element is `content`.
    pub(crate) fn new(kind: PageKind, name: String, content: Element<'a>) -> Self {
        Self {
            kind,
            name,
            body: PageBody::new(content),
        }
    }

    /// The entry of this page: the class or module with its members, read in that order.
    pub(crate) fn entry(&self) -> Entry<RbSig> {
        let summary = self.body.summary();
        let mut members: Vec<Entry<RbSig>> = self
            .body
            .constants()
            .iter()
            .map(|c| c.entry(&self.name))
            .collect();
        for m in self.body.methods(&summary) {
            members.extend(m.entries(&self.name));
        }
        let overview = self.body.overview();
        let mut tags = self.body.tags();
        if let Some(ds) = overview {
            tags.extend(ds.notes());
        }
        let superclass = match self.kind {
            PageKind::Class => self
                .body
                .field(Self::SUPERCLASS)
                .and_then(|dd| dd.inherit_name()),
            PageKind::Module => None,
        };
        let sig = RbSig {
            file: self.body.field(Self::FILE).and_then(|dd| dd.first_line()),
            tags,
            extends: self.body.names(Self::EXTENDS),
            inherits: superclass.is_some(),
            ..Default::default()
        };
        let mut entry = Entry::new(self.kind.word(), self.name.clone(), vec![], sig);
        entry.docs = overview.and_then(|d| d.text());
        entry.bases = superclass
            .into_iter()
            .chain(self.body.names(Self::INCLUDES))
            .collect();
        entry.members = members;
        entry
    }
}
