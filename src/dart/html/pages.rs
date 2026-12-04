//! Reads the member pages' sources and the declaration and library pages of a `dart doc` package.

use super::super::json::Obj;
use super::annotations::leading_annotations;
use super::context::{Cx, arr};
use super::decl::decl_page;
use super::library::library_page;
use super::page::Page;
use crate::model::Unresolved;
use scraper::Html;
use serde_json::json;
use std::collections::BTreeMap;

/// Records the source of every member page by (owner, name), so that a class or library page can
/// read the annotations and `factory` of its members while it is parsed.
pub(super) fn collect_member_decls(kinds: &[Option<Page>], cx: &mut Cx) {
    for page in kinds.iter().flatten() {
        if let Page::Member {
            owner,
            name,
            source,
        } = page
        {
            cx.member_decl
                .entry((owner.clone(), name.clone()))
                .or_insert_with(|| source.clone());
        }
    }
}

/// Reads each page into `root`: the library page, the declaration pages and the member pages.
/// A declaration belongs to the entry library through its `library` directive, or to the one
/// library
/// page given, whatever the directive says. The member pages are returned by (owner, name) with
/// their annotations and `factory` flag, and a typedef is read from the library page, so a sidebar,
/// search or 404 page is ignored.
pub(super) fn read_pages(
    docs: &[Html],
    kinds: &[Option<Page>],
    lib_name: &str,
    lib_dir: &str,
    prefix: &str,
    single: bool,
    root: &mut Obj,
    cx: &mut Cx,
    notes: &mut Vec<Unresolved>,
) -> BTreeMap<(String, String), (Vec<String>, bool)> {
    let mut member_src: BTreeMap<(String, String), (Vec<String>, bool)> = BTreeMap::new();
    for (doc, kind) in docs.iter().zip(kinds) {
        match kind {
            Some(Page::Library { dir, .. }) if dir == lib_dir => {
                library_page(doc, root, prefix, cx);
            }
            Some(Page::Decl {
                kind,
                name,
                library,
                dir,
            }) if library == lib_name
                || single
                || cx.exported.contains(&(dir.clone(), name.clone())) =>
            {
                if let Some((section, mut o)) = decl_page(doc, kind, name, cx) {
                    o.insert("declaredIn".into(), json!(prefix));
                    o.insert("exportedAs".into(), json!(name));
                    arr(root, section, o);
                }
            }
            Some(Page::Member {
                owner,
                name,
                source,
            }) => {
                let (anns, factory) = leading_annotations(source);
                member_src
                    .entry((owner.clone(), name.clone()))
                    .or_insert((anns, factory));
            }
            Some(Page::Decl { name, library, .. }) => notes.push(Unresolved {
                symbol: None,
                reason: format!("{name} skipped: it belongs to library {library}"),
            }),
            Some(Page::Library { .. } | Page::Typedef) | None => {}
        }
    }
    member_src
}
