//! The state of one `dart doc` read, shared by the pages it reads: the libraries, the type links
//! found and the names left unlinked.

use super::page_kind::PageKind;
use crate::languages::dart::package::Package;
use std::collections::{BTreeMap, BTreeSet};

/// What one read knows about the package while it reads its pages.
pub(crate) struct Context {
    /// The package the pages document.
    pub(super) package: String,
    /// Library directory (`demo_lib`) to the id prefix of its entry file.
    pub(super) libs: BTreeMap<String, String>,
    /// Type name to the libraries its links point to.
    pub(super) refs: BTreeMap<String, BTreeSet<String>>,
    /// Identifiers that appear in types without a link.
    pub(super) unlinked: BTreeSet<String>,
    /// Type parameter names on the declaration page last read.
    pub(super) tparams: BTreeSet<String>,
    /// The source each member page declares, by (owner, name).
    pub(super) member_decl: BTreeMap<(String, String), String>,
    /// The entry library's name: the owner of its top-level members.
    pub(super) lib: String,
    /// The declarations the entry library lists, as (directory, name).
    pub(super) exported: BTreeSet<(String, String)>,
}

impl Context {
    /// Records that a type named `name` is declared in `lib`, as a link on a page says.
    pub(crate) fn record_link(&mut self, name: String, lib: String) {
        self.refs.entry(name).or_default().insert(lib);
    }

    /// Records the identifiers of a type that a page leaves unlinked.
    pub(crate) fn record_unlinked(&mut self, names: Vec<String>) {
        self.unlinked.extend(names);
    }

    /// Records the source each member page declares, before any page is read, so that a class page
    /// can tell which of its rows are getters and setters.
    pub(super) fn collect_member_decls(&mut self, kinds: &[Option<PageKind<'_>>]) {
        for kind in kinds.iter().flatten() {
            if let PageKind::Member(member) = kind {
                let (owner, name, source) = member.source();
                self.member_decl.entry((owner, name)).or_insert(source);
            }
        }
    }

    /// The libraries each referenced type name is declared in: the links the pages make, and the
    /// classes and stubs the package declares, which belong to its entry library.
    pub(super) fn referenced(&self, pkg: &Package, prefix: &str) -> BTreeMap<String, Vec<String>> {
        let mut map: BTreeMap<String, Vec<String>> = self
            .refs
            .iter()
            .map(|(n, libs)| (n.clone(), libs.iter().cloned().collect()))
            .collect();
        let names = pkg
            .classes
            .iter()
            .map(|e| e.name.clone())
            .chain(pkg.hidden.iter().map(|s| s.name.clone()));
        for name in names {
            map.entry(name).or_insert_with(|| vec![prefix.to_string()]);
        }
        map
    }
}
