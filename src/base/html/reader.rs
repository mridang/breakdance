//! The shared reader: walks a rendered page with a dialect's layout and builds one entry per object,
//! with its members, for the dialect to turn into its own output.

use super::entry::Entry;
use super::layout::Layout;
use super::page::Page;
use super::query::Queries;
use anyhow::Result;
use scraper::ElementRef;

/// What a dialect supplies to the shared reader: its layout, how it parses an object's signature
/// text, and any refinement that needs the object's parent.
pub trait Dialect {
    /// Where the dialect's objects sit in a rendered page.
    const LAYOUT: Layout;
    /// The dialect's parsed signature for one object.
    type Sig: Default;
    /// Parses an object's signature text, given its kind and its labels.
    fn parse_sig(&self, kind: &str, sig_text: &str, labels: &[String]) -> Self::Sig;
    /// Adjusts an entry once it is read; `parent_kind` is the kind of the object it nests in.
    fn refine(&self, _entry: &mut Entry<Self::Sig>, _parent_kind: Option<&str>) {}
}

/// Reads the objects of a page with one dialect's layout.
pub struct Reader<D: Dialect> {
    pub dialect: D,
}

impl<D: Dialect> Reader<D> {
    /// Every object not nested in another object, each with its members read recursively.
    pub fn objects(&self, page: &Page) -> Result<Vec<Entry<D::Sig>>> {
        let queries = Queries::new(D::LAYOUT)?;
        Ok(queries
            .child_objects(page.root())
            .into_iter()
            .filter_map(|el| self.read(&queries, el, None))
            .collect())
    }

    fn read(&self, q: &Queries, el: ElementRef<'_>, parent: Option<&str>) -> Option<Entry<D::Sig>> {
        let kind = q.kind_of(&el)?;
        let path = q.path_of(&el, kind)?;
        let labels = q.labels_of(&el);
        let sig = self.dialect.parse_sig(kind, &q.signature_of(&el), &labels);
        let mut entry = Entry::new(kind, path, labels, sig);
        entry.bases = q.bases_of(&el);
        entry.docs = q.docs_of(&el);
        if q.layout.nests_in.contains(&kind) {
            entry.members = q
                .child_objects(el)
                .into_iter()
                .filter_map(|kid| self.read(q, kid, Some(kind)))
                .collect();
        }
        self.dialect.refine(&mut entry, parent);
        Some(entry)
    }
}

#[cfg(test)]
#[path = "reader.test.rs"]
mod tests;
