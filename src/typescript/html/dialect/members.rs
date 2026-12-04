//! Reads the members of class, interface and enum pages from their `tsd-member` sections.

use super::*;

/// Member sections in page order, then the index signatures of the page.
pub(crate) fn members(p: &HtmlPage, root: ElementRef) -> Vec<Entry<TsSig>> {
    let instance = matches!(p.kind, PageKind::Class | PageKind::Interface);
    let mut out = vec![];
    for section in all(root, "section.tsd-member") {
        out.extend(member(p, section, instance));
    }
    for li in all(root, "li.tsd-index-signature") {
        out.extend(signatures::index(p, li));
    }
    out
}

/// The entries of one member section: one per signature, then the merged accessor.
fn member(p: &HtmlPage, section: ElementRef, instance: bool) -> Vec<Entry<TsSig>> {
    let Some(h3) = one(section, "h3") else {
        return vec![];
    };
    let name = first_child(h3, "span", None)
        .map(|e| Source::Text.read(e))
        .unwrap_or_default();
    if name.is_empty() {
        return vec![note(&p.id, "member without a name")];
    }
    let tags = tag_texts(h3);
    let is_static = tags.iter().any(|t| t == "Static");
    let sep = if instance && !is_static { '#' } else { '.' };
    let base = format!("{}{sep}{name}", p.id);
    let (visibility, modifiers) = (visibility_of(section, &tags), tag_modifiers(&tags));
    let mut out = vec![];
    let mut getset = vec![];
    for (scope_el, sig_el) in signature_slots(section) {
        let s = read_entry(scope_el, sig_el);
        let (kind, path, vis, mods) = match s.kind.as_deref() {
            Some(K_GET) | Some(K_SET) => {
                getset.push(s);
                continue;
            }
            Some(K_ENUM) => (
                "enum_case",
                format!("{}.{name}", p.id),
                Visibility::Public,
                vec![],
            ),
            Some(K_CTOR) => ("constructor", base.clone(), visibility, modifiers.clone()),
            Some(K_PROP) => ("property", base.clone(), visibility, modifiers.clone()),
            _ if s.sig.params.is_some() => ("method", base.clone(), visibility, modifiers.clone()),
            _ => ("property", base.clone(), visibility, modifiers.clone()),
        };
        let mut e = sig_object(kind, &name, path, s);
        place(&mut e, Some(p.id.clone()), vis, mods);
        out.push(e);
    }
    if !getset.is_empty() {
        let parent = Some(p.id.clone());
        out.extend(accessors::accessor(
            &name,
            base,
            getset,
            parent,
            (visibility, modifiers),
        ));
    }
    out
}
