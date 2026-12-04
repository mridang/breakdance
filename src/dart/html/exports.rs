//! The declarations the entry library of a `dart doc` package lists, with their library
//! directories.

use super::dom::sel;
use super::page::Page;
use scraper::ElementRef;
use std::collections::BTreeSet;

/// The declarations the entry library lists, as (directory, name). Its page links each one to the
/// page of the library that declares it (`../types_a/ClassA-class.html`), so the links give the
/// exports, and a declaration the entry does not list (a same-named class in another library)
/// does not match.
pub(super) fn exported_decls(
    docs: &[ElementRef],
    kinds: &[Option<Page>],
    entry_dir: &str,
) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    for (doc, kind) in docs.iter().zip(kinds) {
        if !matches!(kind, Some(Page::Library { dir, .. }) if dir == entry_dir) {
            continue;
        }
        for a in doc.select(&sel("a[href]")) {
            out.extend(a.value().attr("href").and_then(|h| decl_link(h, entry_dir)));
        }
    }
    out
}

/// The (directory, name) a link to a declaration page names, or `None` for any other link.
fn decl_link(href: &str, entry_dir: &str) -> Option<(String, String)> {
    let path = href.split('#').next()?;
    if path.starts_with("http") {
        return None;
    }
    let path = path.trim_start_matches("../");
    let (dir, file) = match path.split_once('/') {
        Some((d, f)) => (d, f),
        None => (entry_dir, path),
    };
    let (name, kind) = file.strip_suffix(".html")?.rsplit_once('-')?;
    let declared = matches!(
        kind,
        "class" | "enum" | "mixin" | "extension" | "extension-type" | "typedef"
    );
    declared.then(|| (dir.to_string(), name.to_string()))
}
