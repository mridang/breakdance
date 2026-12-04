//! Shared symbol helpers: where a member sits, visibility, labels and the base of a symbol.

use super::helpers::{last_seg, underscore_private};
use crate::model::{Kind, Symbol, Visibility};
use crate::python::html::Object;

/// Where a member sits: a module's member, or a class's member (and whether the class is an enum).
#[derive(Clone, Copy)]
pub(super) enum MemberCx {
    Module,
    Class { enum_class: bool },
}

pub(super) fn vis(public: bool) -> Visibility {
    if public {
        Visibility::Public
    } else {
        Visibility::Private
    }
}

pub(super) fn has_label(o: &Object, label: &str) -> bool {
    o.labels.iter().any(|l| l == label)
}

/// The symbol every object starts from: its id, parent, visibility, internal flag and docstring.
pub(super) fn base_symbol(
    path: &str,
    kind: Kind,
    o: &Object,
    parent: &str,
    public: bool,
) -> Symbol {
    let name = last_seg(path);
    let mut s = Symbol::new(path, kind, name);
    s.parent = Some(parent.to_string());
    s.visibility = vis(public);
    s.internal = underscore_private(name);
    s.docs = o.docs.clone();
    s
}
