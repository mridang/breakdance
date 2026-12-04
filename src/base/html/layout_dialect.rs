//! A dialect whose objects follow a declarative layout: the reader walks the page with the layout's
//! selectors and asks the dialect to parse each signature and refine each entry.

use super::entry::Entry;
use super::layout::Layout;
use super::page::Page;
use super::query::Queries;
use super::reader::Dialect;
use anyhow::Result;
use scraper::ElementRef;

/// What a layout-driven dialect supplies: its layout, how it parses an object's signature text, and
/// any refinement that needs the object's parent.
pub trait LayoutDialect {
    /// Where the dialect's objects sit in a rendered page.
    const LAYOUT: Layout;
    /// The dialect's parsed signature for one object.
    type Sig: Default;
    /// Parses an object's signature text, given its kind and its labels.
    fn parse_sig(&self, kind: &str, sig_text: &str, labels: &[String]) -> Self::Sig;
    /// Adjusts an entry once it is read; `parent_kind` is the kind of the object it nests in.
    fn refine(&self, _entry: &mut Entry<Self::Sig>, _parent_kind: Option<&str>) {}
}

impl<T: LayoutDialect> Dialect for T {
    type Sig = T::Sig;

    fn objects(&self, page: &Page) -> Result<Vec<Entry<T::Sig>>> {
        let queries = Queries::new(T::LAYOUT)?;
        Ok(queries
            .child_objects(page.root())
            .into_iter()
            .filter_map(|el| read(self, &queries, el, None))
            .collect())
    }
}

fn read<T: LayoutDialect>(
    dialect: &T,
    q: &Queries,
    el: ElementRef<'_>,
    parent: Option<&str>,
) -> Option<Entry<T::Sig>> {
    let kind = q.kind_of(&el)?;
    let path = q.path_of(&el, kind)?;
    let labels = q.labels_of(&el);
    let sig = dialect.parse_sig(kind, &q.signature_of(&el), &labels);
    let mut entry = Entry::new(kind, path, labels, sig);
    entry.bases = q.bases_of(&el);
    entry.docs = q.docs_of(&el);
    if q.layout.nests_in.contains(&kind) {
        entry.members = q
            .child_objects(el)
            .into_iter()
            .filter_map(|kid| read(dialect, q, kid, Some(kind)))
            .collect();
    }
    dialect.refine(&mut entry, parent);
    Some(entry)
}

#[cfg(test)]
#[path = "layout_dialect.test.rs"]
mod tests;
