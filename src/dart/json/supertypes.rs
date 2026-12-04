//! Reads the supertypes of a declaration: its superclass, implemented types, mixins and `on`
//! constraints.

use super::ctx::Ctx;
use super::helpers::{Obj, s, strs};
use super::type_ref::type_ref;
use crate::model::*;

pub(super) fn supertypes(o: &Obj, ctx: &Ctx) -> Vec<Supertype> {
    let mut v = vec![];
    if let Some(e) = s(o, "extends") {
        v.push(Supertype {
            relation: "extends".into(),
            ty: type_ref(e, None, ctx),
        });
    }
    for (key, rel) in [
        ("implements", "implements"),
        ("mixins", "with"),
        ("on", "on"),
    ] {
        for t in strs(o, key) {
            v.push(Supertype {
                relation: rel.into(),
                ty: type_ref(&t, None, ctx),
            });
        }
    }
    v
}
