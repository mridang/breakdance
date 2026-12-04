//! Reads the declaration, the docs, the type parameters and the members of a type page from its
//! sections.

use super::invoke::names_in;
use super::names::section_kind;
use super::text::{all, raw_text};
use super::types::{Item, Pending, Sig};
use crate::base::html::{Entry, Source, has_class};
use scraper::ElementRef;

/// Reads the page's C# declaration, its docs, its type parameters and every member, in page order.
pub(crate) fn page_sections(article: ElementRef<'_>) -> (String, String, Vec<String>, Vec<Item>) {
    let mut decl = String::new();
    let mut docs = String::new();
    let mut tparams = vec![];
    let mut members: Vec<Item> = vec![];
    let mut section: Option<&'static str> = None;
    let mut current: Option<usize> = None;
    let mut pending = Pending::Nothing;
    for el in all(article, "h3, h4, h5, pre, table, div.summary") {
        match el.value().name() {
            "h3" => {
                section = section_kind(el.value().attr("id").unwrap_or(""));
                current = None;
                pending = Pending::Nothing;
            }
            "h4" => {
                let Some(u) = el.value().attr("data-uid") else {
                    continue;
                };
                members.push(member(Some(u), section.unwrap_or(""), String::new()));
                current = Some(members.len() - 1);
                pending = Pending::Nothing;
            }
            "h5" => {
                pending = if has_class(&el, "declaration") {
                    Pending::Decl
                } else if el
                    .value()
                    .attr("id")
                    .is_some_and(|i| i.ends_with("_syntax"))
                {
                    Pending::Syntax
                } else if has_class(&el, "typeParameters") {
                    Pending::TypeParams
                } else {
                    Pending::Other
                };
            }
            "pre" => match std::mem::take(&mut pending) {
                Pending::Decl => {
                    if let Some(i) = current {
                        members[i].sig.decl = raw_text(el);
                    }
                }
                Pending::Syntax => decl = raw_text(el),
                _ => {}
            },
            "table" => {
                let p = std::mem::take(&mut pending);
                if p == Pending::TypeParams {
                    let names = names_in(el);
                    match current {
                        Some(i) => members[i].sig.tparams = names,
                        None => tparams = names,
                    }
                } else if p == Pending::Nothing && current.is_none() && section == Some("field") {
                    for td in all(el, "td:first-child") {
                        members.push(member(None, "field", Source::Text.read(td)));
                    }
                }
            }
            _ => {
                let t = Source::Text.read(el);
                match current {
                    Some(i) => members[i].docs = Some(t),
                    None => docs = t,
                }
            }
        }
    }
    (decl, docs, tparams, members)
}

/// A member entry: a uid heading, or an enum case row named by its declaration text.
fn member(uid: Option<&str>, kind: &'static str, decl: String) -> Item {
    let path = uid.map_or_else(|| decl.clone(), str::to_string);
    let sig = Sig {
        uid: uid.map(str::to_string),
        decl,
        ..Default::default()
    };
    let mut e = Entry::new(kind, path, vec![], sig);
    e.docs = Some(String::new());
    e
}
