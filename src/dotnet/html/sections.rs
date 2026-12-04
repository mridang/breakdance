//! Reads the declaration, the docs, the type parameters and the members of a type page from its
//! sections.

use super::invoke::names_in;
use super::names::section_kind;
use super::text::{all, raw_text, text_of};
use super::types::{Member, Pending};
use scraper::ElementRef;

/// Reads the page's C# declaration, its docs, its type parameters and every member, in page order.
pub(crate) fn page_sections(article: ElementRef<'_>) -> (String, String, Vec<String>, Vec<Member>) {
    let mut decl = String::new();
    let mut docs = String::new();
    let mut tparams = vec![];
    let mut members: Vec<Member> = vec![];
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
                members.push(Member {
                    uid: Some(u.to_string()),
                    kind: section,
                    decl: String::new(),
                    docs: String::new(),
                    tparams: vec![],
                });
                current = Some(members.len() - 1);
                pending = Pending::Nothing;
            }
            "h5" => {
                let class = el.value().attr("class").unwrap_or("");
                pending = if class.split_whitespace().any(|c| c == "declaration") {
                    Pending::Decl
                } else if el
                    .value()
                    .attr("id")
                    .is_some_and(|i| i.ends_with("_syntax"))
                {
                    Pending::Syntax
                } else if class.split_whitespace().any(|c| c == "typeParameters") {
                    Pending::TypeParams
                } else {
                    Pending::Other
                };
            }
            "pre" => match std::mem::take(&mut pending) {
                Pending::Decl => {
                    if let Some(i) = current {
                        members[i].decl = raw_text(el);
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
                        Some(i) => members[i].tparams = names,
                        None => tparams = names,
                    }
                } else if p == Pending::Nothing && current.is_none() && section == Some("field") {
                    for td in all(el, "td:first-child") {
                        members.push(Member {
                            uid: None,
                            kind: Some("field"),
                            decl: text_of(td),
                            docs: String::new(),
                            tparams: vec![],
                        });
                    }
                }
            }
            _ => {
                let t = text_of(el);
                match current {
                    Some(i) => members[i].docs = t,
                    None => docs = t,
                }
            }
        }
    }
    (decl, docs, tparams, members)
}
