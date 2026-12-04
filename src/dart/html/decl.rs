//! Reads one declaration page (a class, mixin, enum, extension or extension type) into an entry.

use super::context::Cx;
use super::decl_members::decl_members;
use super::dom::sel;
use super::entries::entry;
use super::inheritance::decl_inheritance;
use super::sig::Sig;
use super::summary::doc_lines;
use super::typeparams::type_params;
use crate::base::html::{Entry, Source};
use scraper::ElementRef;

/// Reads a declaration page into an entry whose labels are its modifiers, whose bases are its
/// supertypes and whose members are the entries of its summary rows. The name, docs, modifiers,
/// type parameters and supertypes are read from the main content of `doc`.
pub(super) fn decl_page(
    doc: ElementRef,
    kind: &str,
    name: &str,
    cx: &mut Cx,
) -> Option<Entry<Sig>> {
    let main = doc.select(&sel("#dartdoc-main-content")).next()?;
    let kind = match kind {
        "class" => "class",
        "mixin" => "mixin",
        "enum" => "enum",
        "extension" => "extension",
        "extension-type" => "extension-type",
        _ => return None,
    };
    let mut e = entry(kind, name);
    e.sig.type_params = type_params(main);
    cx.tparams = e.sig.type_params.iter().map(|t| t.name.clone()).collect();
    e.docs = decl_docs(main);
    e.labels = modifiers(main);
    decl_inheritance(main, &mut e, cx);
    e.members = decl_members(main, name, kind == "enum", cx);
    Some(e)
}

/// The docs of a declaration, as the lines of its description paragraphs.
fn decl_docs(main: ElementRef) -> Option<String> {
    let paras = sel("p, pre");
    let docs: Vec<String> = main
        .select(&sel("section.desc"))
        .flat_map(|d| {
            d.select(&paras)
                .map(|p| p.text().collect::<String>())
                .collect::<Vec<_>>()
        })
        .map(|p| p.trim().to_string())
        .collect();
    (!docs.is_empty()).then(|| doc_lines(&docs.join("\n\n")))
}

/// The modifier badges of a declaration heading, named as the dump names them.
fn modifiers(main: ElementRef) -> Vec<String> {
    main.select(&sel("h1 a.feature"))
        .filter_map(|f| match Source::Text.read(f).as_str() {
            "abstract" | "interface" | "base" | "final" | "sealed" => Some(Source::Text.read(f)),
            "mixin" => Some("mixinClass".to_string()),
            _ => None,
        })
        .collect()
}
