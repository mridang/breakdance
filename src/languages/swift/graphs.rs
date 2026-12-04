//! Turns the page models of the input into symbol graphs: one graph per module, holding the symbols
//! its pages document and the relationships between them. A page's key stands in for a USR, and a
//! link between pages resolves to the page it names.

use super::model::{
    Availability, Doc, DocLine, DocPage, Graph, Ident, KindInfo, Meta, ModuleInfo, Rel, Sym, Ver,
};
use anyhow::{Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

/// Builds the graphs of a set of pages, in module-name order. A module with no public API renders
/// only its module page, which gives an empty graph rather than an error.
pub(crate) fn build(pages: &[DocPage]) -> Result<Vec<Graph>> {
    ensure!(
        !pages.is_empty(),
        "no DocC pages among the inputs (rendered documentation/<module>/... pages)"
    );
    // The first page for a URL or a key wins, so the pairs are inserted last to first.
    let by_url: BTreeMap<String, String> = pages
        .iter()
        .rev()
        .map(|p| (p.url.as_str().to_string(), p.path.key()))
        .collect();
    let keys: BTreeMap<String, &DocPage> = pages.iter().rev().map(|p| (p.path.key(), p)).collect();
    let symbol_keys: BTreeSet<String> = keys
        .iter()
        .filter(|(_, p)| !is_module(p))
        .map(|(key, _)| key.clone())
        .collect();
    let symbols: Vec<(String, Sym, Vec<Rel>)> = keys
        .values()
        .filter(|p| !is_module(p))
        .map(|p| (module_of(p), symbol(p), relations(p, &by_url, &symbol_keys)))
        .collect();
    let modules: BTreeSet<String> = pages
        .iter()
        .filter(|p| is_module(p))
        .map(|p| module_of(p))
        .chain(symbols.iter().map(|(module, _, _)| module.clone()))
        .collect();
    Ok(modules
        .into_iter()
        .map(|module| {
            let mine: Vec<&(String, Sym, Vec<Rel>)> =
                symbols.iter().filter(|(m, _, _)| m == &module).collect();
            Graph {
                metadata: Some(Meta {
                    format_version: Some(Ver {
                        major: 0,
                        minor: 6,
                        patch: 0,
                    }),
                    generator: Some("docc-html".into()),
                }),
                module: ModuleInfo {
                    name: module.clone(),
                },
                symbols: mine.iter().map(|(_, s, _)| s.clone()).collect(),
                relationships: mine.iter().flat_map(|(_, _, r)| r.clone()).collect(),
            }
        })
        .collect())
}

/// Whether the page documents a module.
fn is_module(p: &DocPage) -> bool {
    p.kind == "module"
}

/// The module a page belongs to: the first component of its path.
fn module_of(p: &DocPage) -> String {
    p.path.components().into_iter().next().unwrap_or_default()
}

/// The synthetic identifier of a page, `html:<key>`, which stands in for a USR.
fn usr(key: &str) -> String {
    format!("html:{key}")
}

/// The symbol record of a page, in the shape the converter reads.
fn symbol(p: &DocPage) -> Sym {
    let deprecation = p.deprecated.then(|| Availability {
        domain: "*".into(),
        introduced: None,
        unconditionally_deprecated: true,
    });
    Sym {
        kind: KindInfo {
            identifier: p.kind.into(),
        },
        identifier: Ident {
            precise: usr(&p.path.key()),
        },
        path: p.path.components()[1..].to_vec(),
        decl: p.decl.clone(),
        access: "public".into(),
        doc: p.docs.as_ref().map(|docs| Doc {
            lines: docs.lines().map(|l| DocLine { text: l.into() }).collect(),
        }),
        sig: None,
        generics: p.generics.clone(),
        availability: p.platforms.iter().cloned().chain(deprecation).collect(),
        ext_info: None,
        spi: None,
        outer_tparams: vec![],
    }
}

/// The relationships a page starts: its membership in its parent when the parent is a symbol of
/// the input, the parent's requirement that the badge names, and its supertypes. A supertype link
/// that resolves to an input page targets it, and the rest keep the text as a fallback.
fn relations(
    p: &DocPage,
    by_url: &BTreeMap<String, String>,
    symbol_keys: &BTreeSet<String>,
) -> Vec<Rel> {
    let key = p.path.key();
    let parts = p.path.components();
    let parent = (parts.len() > 2)
        .then(|| parts[..parts.len() - 1].join("/"))
        .filter(|parent| symbol_keys.contains(parent));
    let membership: Vec<Rel> = match parent {
        Some(parent) => once(relation(&key, "memberOf", &parent, None))
            .chain(
                p.requirement
                    .map(|req| relation(&key, req.relationship(), &parent, None)),
            )
            .collect(),
        None => vec![],
    };
    let supers =
        p.supers.iter().map(
            |sup| match sup.link.as_ref().and_then(|l| by_url.get(l.as_str())) {
                Some(target) => relation(&key, sup.relation, target, None),
                None => relation(&key, sup.relation, &sup.text, Some(sup.text.clone())),
            },
        );
    membership.into_iter().chain(supers).collect()
}

/// A relationship from the source page key to the target page key.
fn relation(source: &str, kind: &str, target: &str, fallback: Option<String>) -> Rel {
    Rel {
        kind: kind.into(),
        source: usr(source),
        target: usr(target),
        fallback,
    }
}
