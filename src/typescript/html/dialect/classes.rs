//! Reads class, interface and enum pages with their members.

use super::*;

pub(crate) fn class(p: &HtmlPage, root: ElementRef) -> Vec<Entry<TsSig>> {
    let interface = p.kind == PageKind::Interface;
    let mut e = pages::page_object(p, root, if interface { "interface" } else { "class" });
    if p.is_abstract {
        place(
            &mut e,
            parent_of(p),
            Visibility::Public,
            vec!["abstract".into()],
        );
    }
    e.sig.sig.tparams = p.generics.clone();
    e.extra
        .insert("supertypes".into(), json!(supertypes::supertypes(p, root)));
    e.members = members::members(p, root);
    if interface {
        e.members.extend(signatures::calls(p, root));
    }
    vec![e]
}

pub(crate) fn enumeration(p: &HtmlPage, root: ElementRef) -> Vec<Entry<TsSig>> {
    let mut e = pages::page_object(p, root, "enum");
    e.members = members::members(p, root);
    vec![e]
}
