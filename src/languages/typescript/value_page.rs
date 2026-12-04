//! The variable, constant and type alias page reader: the entry takes the type and value its
//! declaration signature prints.

use super::declaration::Declaration;
use super::model::{PageHeader, PageKind, TsSig, unresolved};
use super::node::Element;
use super::signature::SigText;
use crate::base::html::Entry;

/// The entry of a value page, or a note when its declaration signature is missing.
pub(crate) fn entries(root: Element, p: &PageHeader) -> Vec<Entry<TsSig>> {
    let decl = Declaration(root);
    let Some(sig_el) = decl.signature() else {
        return vec![unresolved(&p.id, "page has no declaration signature")];
    };
    let kind = match p.kind {
        PageKind::Variable if p.is_const => "constant",
        PageKind::Variable => "variable",
        _ => "type_alias",
    };
    let page = decl.page_entry(p, kind);
    vec![Entry {
        sig: TsSig {
            sig: SigText {
                tparams: p.generics.clone(),
                ..SigText::parse(&sig_el.text())
            },
            ..page.sig
        },
        ..page
    }]
}
