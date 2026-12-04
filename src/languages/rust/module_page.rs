//! A module page, or the crate root: the module itself, its re-exports and the crate's version.

use super::model::{Draft, Extras, Found, Reading, RustSig};
use super::page::Head;
use super::read::Skip;
use super::signature::Reexport;
use crate::base::html::{Entry, Node};
use crate::model::{Kind, Symbol, Visibility};

/// A page whose body class is `mod`.
pub(crate) struct ModulePage<'a> {
    /// The page's head: its module path, name and version.
    head: Head<'a>,
}

impl<'a> ModulePage<'a> {
    /// The crate's version, shown in the sidebar of the crate root.
    const CRATE_VERSION: &'static str = ".sidebar-crate .version";
    /// The term of each re-export listed on the page.
    const REEXPORTS: &'static str = "dl.reexports > dt";
    /// The link of a re-export, whose title names the item it links to.
    const TARGET: &'static str = "a[title]";

    /// The page of the module the head names.
    pub(crate) fn new(head: Head<'a>) -> Self {
        Self { head }
    }

    /// The module's entry; the crate root when the module path has no `::`.
    pub(crate) fn entry(&self) -> Entry<RustSig> {
        let is_root = self.is_root();
        self.read().into_entry("mod", self.head.version(), is_root)
    }

    /// True when the page is the crate root.
    fn is_root(&self) -> bool {
        self.head.module() == self.head.krate()
    }

    /// Reads the module's own draft, then its re-exports.
    fn read(&self) -> Reading {
        let module = self.head.module();
        let is_root = self.is_root();
        let parent = if is_root {
            None
        } else {
            module.rsplit_once("::").map(|(p, _)| p.to_string())
        };
        let symbol = Symbol {
            parent,
            visibility: Visibility::Public,
            docs: self.head.docs(),
            ..Symbol::new(module, Kind::Package, self.head.name())
        };
        let own = Draft {
            symbol,
            extras: Extras {
                rust_kind: Some(if is_root { "crate" } else { "module" }),
                crate_version: if is_root {
                    self.head
                        .node()
                        .first(Self::CRATE_VERSION)
                        .map(|v| v.text_without(Skip::Nothing.selectors()))
                } else {
                    None
                },
                html_gaps: is_root,
                ..Extras::default()
            },
        };
        let found = Found::concat(
            self.head
                .node()
                .all(Self::REEXPORTS)
                .into_iter()
                .map(|dt| self.reexport(dt))
                .collect(),
        );
        Reading { own, found }
    }

    /// Reads one re-export. A re-export of this crate's item is followed to its page, one of
    /// another crate becomes an `Other` member, and one with no link to its item is a gap.
    fn reexport(&self, dt: Node<'_>) -> Found {
        let module = self.head.module();
        let Some(re) = Reexport::parse(&dt.text_without(Skip::Nothing.selectors())) else {
            return Found::default();
        };
        let name = re.export_name();
        let export = format!("{module}::{name}");
        let target = dt
            .first(Self::TARGET)
            .and_then(|a| a.attr("title"))
            .and_then(|t| t.split_once(' ').map(|(_, p)| p.to_string()));
        match target {
            Some(t) if t.split("::").next() == Some(self.head.krate()) => {
                Found::reexport(t, export)
            }
            Some(t) => {
                let symbol = Symbol {
                    parent: Some(module.to_string()),
                    visibility: Visibility::Public,
                    ..Symbol::new(export, Kind::Other, name)
                };
                Found::member(Draft {
                    symbol,
                    extras: Extras {
                        reexport_of: Some(t),
                        ..Extras::default()
                    },
                })
            }
            None => Found::gap(&export, "re-export without a link to its item"),
        }
    }
}
