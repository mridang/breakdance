//! A module page, or the crate root: the module itself, its re-exports and the crate's version.

use super::draft::Draft;
use super::head::Head;
use super::node::{Node, Skip};
use super::reading::{Found, Reading};
use super::reexport::Reexport;
use super::rust_sig::RustSig;
use crate::base::html::Entry;
use crate::model::{Kind, Symbol, Visibility};

/// A page whose body class is `mod`.
pub(crate) struct ModulePage<'a> {
    head: Head<'a>,
}

impl<'a> ModulePage<'a> {
    const CRATE_VERSION: &'static str = ".sidebar-crate .version";
    const REEXPORTS: &'static str = "dl.reexports > dt";
    const TARGET: &'static str = "a[title]";

    pub(crate) fn new(head: Head<'a>) -> Self {
        Self { head }
    }

    /// The module's entry; the crate root when the module path has no `::`.
    pub(crate) fn entry(&self) -> Entry<RustSig> {
        let is_root = self.is_root();
        self.read().into_entry("mod", self.head.version(), is_root)
    }

    fn is_root(&self) -> bool {
        self.head.module() == self.head.krate()
    }

    fn read(&self) -> Reading {
        let module = self.head.module();
        let is_root = self.is_root();
        let mut sym = Symbol::new(module, Kind::Package, self.head.name());
        sym.visibility = Visibility::Public;
        sym.parent = if is_root {
            None
        } else {
            module.rsplit_once("::").map(|(p, _)| p.to_string())
        };
        let mut own = Draft::new(sym);
        own.extras.rust_kind = Some(if is_root { "crate" } else { "module" });
        own.symbol.docs = self.head.docs();
        if is_root {
            own.extras.crate_version = self
                .head
                .node()
                .first(Self::CRATE_VERSION)
                .map(|v| v.text(Skip::Nothing));
            own.extras.html_gaps = true;
        }
        let mut found = Found::default();
        for dt in self.head.node().select(Self::REEXPORTS) {
            self.reexport(dt, &mut found);
        }
        Reading { own, found }
    }

    /// Records one re-export. A re-export of this crate's item is followed to its page, one of
    /// another crate becomes an `Other` member, and one with no link to its item is a gap.
    fn reexport(&self, dt: Node<'_>, found: &mut Found) {
        let module = self.head.module();
        let Some(re) = Reexport::parse(&dt.text(Skip::Nothing)) else {
            return;
        };
        let name = re.export_name();
        let export = format!("{module}::{name}");
        let target = dt
            .first(Self::TARGET)
            .map(|a| a.attr("title"))
            .and_then(|t| t.split_once(' ').map(|(_, p)| p.to_string()));
        match target {
            Some(t) if t.split("::").next() == Some(self.head.krate()) => {
                found.reexports.push((t, export));
            }
            Some(t) => {
                let mut d = Draft::new(Symbol::new(export, Kind::Other, name));
                d.symbol.parent = Some(module.to_string());
                d.symbol.visibility = Visibility::Public;
                d.extras.reexport_of = Some(t);
                found.members.push(d);
            }
            None => found.gap(&export, "re-export without a link to its item"),
        }
    }
}
