//! The library pages of a package, and the id prefix each library's declarations get.

use super::context::Context;
use super::page_kind::PageKind;
use crate::model::Unresolved;

/// One library page: its name, the directory of its page and its entry file, when it names one.
pub(super) struct Library {
    pub(super) name: String,
    pub(super) dir: String,
    pub(super) entry: Option<String>,
}

impl Library {
    /// The library pages among the pages, the one named like the package first.
    pub(super) fn collect(kinds: &[Option<PageKind<'_>>], package: &str) -> Vec<Library> {
        let mut libs: Vec<Library> = kinds
            .iter()
            .filter_map(|k| match k {
                Some(PageKind::Library(lib)) => Some(Library {
                    name: lib.name().to_string(),
                    dir: lib.dir().to_string(),
                    entry: lib.entry(),
                }),
                _ => None,
            })
            .collect();
        libs.sort_by_key(|l| l.name != package);
        libs
    }
}

impl Context {
    /// Maps each library directory to the id prefix of its declarations. The entry library keeps
    /// its prefix, and so does a library whose declarations the entry re-exports; any other library
    /// is noted as skipped, since a snapshot holds one library.
    pub(super) fn register_libraries(
        &mut self,
        libs: &[Library],
        lib_name: &str,
        prefix: &str,
        notes: &mut Vec<Unresolved>,
    ) {
        for lib in libs {
            let exported = self.exported.iter().any(|(dir, _)| dir == &lib.dir);
            if lib.name == lib_name || exported {
                self.libs.insert(lib.dir.clone(), prefix.to_string());
            } else {
                notes.push(Unresolved {
                    symbol: None,
                    reason: format!("library {} skipped: one library per snapshot", lib.name),
                });
                self.libs.insert(
                    lib.dir.clone(),
                    format!("package:{}/{}.dart", self.package, lib.name),
                );
            }
        }
    }
}
