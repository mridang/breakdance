//! Finds the library of each `dart doc` page and the package name the pages give.

use super::context::Cx;
use super::dom::sel;
use super::page::Page;
use crate::base::html::Source;
use crate::model::Unresolved;
use anyhow::{Result, anyhow};
use scraper::ElementRef;

/// The package name the first page that names one gives, or an error when none does.
pub(super) fn package_name(docs: &[ElementRef]) -> Result<String> {
    docs.iter()
        .find_map(|d| {
            d.select(&sel(".package-name"))
                .next()
                .map(|e| Source::Text.read(e))
        })
        .filter(|p| !p.is_empty())
        .ok_or_else(|| anyhow!("dart HTML pages name no package (dartdoc layout)"))
}

/// The library pages among the inputs, as (name, directory, entry file). The entry library, the one
/// named like the package, comes first.
pub(super) fn library_pages(
    kinds: &[Option<Page>],
    package: &str,
) -> Vec<(String, String, Option<String>)> {
    let mut libraries: Vec<(String, String, Option<String>)> = kinds
        .iter()
        .filter_map(|k| match k {
            Some(Page::Library { name, dir, entry }) => {
                Some((name.clone(), dir.clone(), entry.clone()))
            }
            _ => None,
        })
        .collect();
    libraries.sort_by_key(|(n, _, _)| n.as_str() != package);
    libraries
}

/// Maps each library directory to the id prefix of its declarations. The entry library keeps its
/// prefix, and so does a library whose declarations the entry re-exports; any other library is
/// noted as skipped, since a snapshot holds one library.
pub(super) fn register_libraries(
    cx: &mut Cx,
    libraries: &[(String, String, Option<String>)],
    lib_name: &str,
    prefix: &str,
    notes: &mut Vec<Unresolved>,
) {
    for (n, d, _) in libraries {
        let exported = cx.exported.iter().any(|(dir, _)| dir == d);
        if n == lib_name || exported {
            cx.libs.insert(d.clone(), prefix.to_string());
        } else {
            notes.push(Unresolved {
                symbol: None,
                reason: format!("library {n} skipped: one library per snapshot"),
            });
            cx.libs
                .insert(d.clone(), format!("package:{}/{}.dart", cx.package, n));
        }
    }
}
