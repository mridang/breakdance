//! Collects the declaration, documentation and extra blocks that follow a heading on a page.

use super::links::{Links, flatten};
use crate::base::html::{collapse_whitespace, has_class};
use scraper::ElementRef;

pub(crate) fn following(
    el: ElementRef,
    own: &str,
    links: &mut Links,
) -> (Option<String>, String, Vec<String>) {
    let (mut decl, mut docs, mut extra) = (None, vec![], vec![]);
    for sib in el.next_siblings().filter_map(ElementRef::wrap) {
        let pre = match sib.value().name() {
            "pre" => Some(sib),
            "div" if has_class(&sib, "Documentation-declaration") => sib
                .descendants()
                .filter_map(ElementRef::wrap)
                .find(|e| e.value().name() == "pre"),
            "p" => {
                docs.push(collapse_whitespace(&flatten(sib, own, links)));
                continue;
            }
            "ul" | "ol" => continue,
            _ => break,
        };
        if let Some(pre) = pre {
            let text = flatten(pre, own, links);
            if decl.is_none() {
                decl = Some(text);
            } else {
                extra.push(text);
            }
        }
    }
    (decl, docs.join("\n\n"), extra)
}
