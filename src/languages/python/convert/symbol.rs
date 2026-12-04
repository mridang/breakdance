//! The symbol every object starts from: its id, parent, visibility, internal flag and docstring.

use super::Ctx;
use super::name::Name;
use crate::languages::python::html::Object;
use crate::model::{Kind, Symbol, Visibility};

impl Ctx<'_> {
    pub(super) fn base_symbol(
        path: &str,
        kind: Kind,
        o: &Object,
        parent: &str,
        public: bool,
    ) -> Symbol {
        let name = Name(path).last();
        let mut s = Symbol::new(path, kind, name);
        s.parent = Some(parent.to_string());
        s.visibility = if public {
            Visibility::Public
        } else {
            Visibility::Private
        };
        s.internal = Name(name).is_private();
        s.docs = o.docs.clone();
        s
    }
}
