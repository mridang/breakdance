//! Reads namespace, function, variable and type alias pages.

use super::*;

/// The entry of a page itself: its id, owner, doc comment and location.
pub(crate) fn page_object(p: &HtmlPage, root: ElementRef, kind: &'static str) -> Entry<TsSig> {
    let mut e = object(
        kind,
        &p.name,
        p.id.clone(),
        p.labels.clone(),
        TsSig::default(),
    );
    place(&mut e, parent_of(p), Visibility::Public, vec![]);
    stamp_doc(&mut e, &read_doc(&page_comments(root), &p.labels));
    let location = page_aside(root).and_then(location_of);
    stamp_where(&mut e, &location, &[]);
    e
}

pub(crate) fn namespace(p: &HtmlPage, root: ElementRef) -> Vec<Entry<TsSig>> {
    let kind = if p.kind == PageKind::Module {
        "module"
    } else {
        "namespace"
    };
    vec![page_object(p, root, kind)]
}

/// One entry per overload of the function.
pub(crate) fn function(p: &HtmlPage, root: ElementRef) -> Vec<Entry<TsSig>> {
    let mut out = vec![];
    for li in all(root, "div.col-content ul.tsd-signatures > li") {
        let Some(sig_el) = first_child(li, "div", Some("tsd-signature")) else {
            continue;
        };
        let mut e = sig_object("function", &p.name, p.id.clone(), read_entry(li, sig_el));
        place(&mut e, parent_of(p), Visibility::Public, vec![]);
        out.push(e);
    }
    if out.is_empty() {
        out.push(page_object(p, root, "function"));
    }
    out
}

pub(crate) fn value(p: &HtmlPage, root: ElementRef) -> Vec<Entry<TsSig>> {
    let Some(sig_el) = all(root, "div.col-content > div.tsd-signature")
        .into_iter()
        .next()
    else {
        return vec![note(&p.id, "page has no declaration signature")];
    };
    let kind = match p.kind {
        PageKind::Variable if p.is_const => "constant",
        PageKind::Variable => "variable",
        _ => "type_alias",
    };
    let mut e = page_object(p, root, kind);
    e.sig.sig = parse_sig(&Source::Text.read(sig_el));
    e.sig.sig.tparams = p.generics.clone();
    vec![e]
}
