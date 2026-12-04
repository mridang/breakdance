//! The Dart dialect: reads one `dart doc` page into its entries through the shared reader.

use super::context::Context;
use super::doc::Doc;
use super::node::Node;
use super::page_kind::PageKind;
use crate::base::html::{Dialect, Entry, Page};
use crate::languages::dart::package::Sig;
use crate::model::Unresolved;
use anyhow::Result;
use std::cell::RefCell;

/// Reads the pages of one package. A declaration belongs to the entry library through its
/// `library` directive, or to the one library page given, whatever the directive says.
pub(super) struct Dart {
    pub(super) cx: RefCell<Context>,
    pub(super) notes: RefCell<Vec<Unresolved>>,
    pub(super) lib_name: String,
    pub(super) lib_dir: String,
    pub(super) prefix: String,
    pub(super) single: bool,
}

impl Dialect for Dart {
    type Sig = Sig;

    /// The entries of a page: the library page's members and typedefs, a declaration with its
    /// members, or a member page with the annotations and `factory` its source declares. A sidebar,
    /// search or 404 page has none.
    fn objects(&self, page: &Page) -> Result<Vec<Entry<Sig>>> {
        let doc = Doc::new(Node::wrap(page.root()));
        let mut cx = self.cx.borrow_mut();
        Ok(match PageKind::of(&doc) {
            Some(PageKind::Library(lib)) if lib.dir() == self.lib_dir => {
                lib.entries(&self.prefix, &mut cx)
            }
            Some(PageKind::Declaration(decl))
                if decl.library() == self.lib_name
                    || self.single
                    || cx
                        .exported
                        .contains(&(decl.dir().to_string(), decl.name().to_string())) =>
            {
                let mut e = decl.entry(&mut cx);
                e.sig.declared_in = Some(self.prefix.clone());
                vec![e]
            }
            Some(PageKind::Member(member)) => vec![member.entry()],
            Some(PageKind::Declaration(decl)) => {
                self.notes.borrow_mut().push(Unresolved {
                    symbol: None,
                    reason: format!(
                        "{} skipped: it belongs to library {}",
                        decl.name(),
                        decl.library()
                    ),
                });
                vec![]
            }
            Some(PageKind::Library(_) | PageKind::Typedef) | None => vec![],
        })
    }
}
