//! The Dart dialect: reads one `dart doc` page into its entries through the shared reader.

use super::super::json::Obj;
use super::annotations::leading_annotations;
use super::classify::classify;
use super::context::Cx;
use super::decl::decl_page;
use super::entries::{Declared, Sig, Source, entry};
use super::library::library_page;
use super::page::Page as Kind;
use crate::base::html::{Dialect, Entry, Page};
use crate::model::Unresolved;
use anyhow::Result;
use serde_json::json;
use std::cell::RefCell;

/// Reads the pages of one package. A declaration belongs to the entry library through its
/// `library` directive, or to the one library page given, whatever the directive says.
pub(super) struct Dart {
    pub(super) cx: RefCell<Cx>,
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
        let doc = page.root();
        let mut cx = self.cx.borrow_mut();
        Ok(match classify(doc) {
            Some(Kind::Library { dir, .. }) if dir == self.lib_dir => {
                library_page(doc, &self.prefix, &mut cx)
            }
            Some(Kind::Decl {
                kind,
                name,
                library,
                dir,
            }) if library == self.lib_name
                || self.single
                || cx.exported.contains(&(dir.clone(), name.clone())) =>
            {
                let mut e = decl_page(doc, &kind, &name, &mut cx);
                if let Some(e) = e.as_mut() {
                    e.sig.declared = Some(Declared {
                        declared_in: self.prefix.clone(),
                        exported_as: name,
                    });
                }
                e.into_iter().collect()
            }
            Some(Kind::Member {
                owner,
                name,
                source,
            }) => {
                let (anns, factory) = leading_annotations(&source);
                let mut o = Obj::new();
                o.insert("name".into(), json!(name));
                let mut e = entry("member", o);
                e.sig.source = Some(Source {
                    owner,
                    annotations: anns,
                    factory,
                });
                vec![e]
            }
            Some(Kind::Decl { name, library, .. }) => {
                self.notes.borrow_mut().push(Unresolved {
                    symbol: None,
                    reason: format!("{name} skipped: it belongs to library {library}"),
                });
                vec![]
            }
            Some(Kind::Library { .. } | Kind::Typedef) | None => vec![],
        })
    }
}
