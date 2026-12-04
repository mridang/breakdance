//! Writes a declaration entry as the dump object the JSON adapter reads, without its members.

use super::super::json::Obj;
use super::render::common;
use super::sig::{Role, Sig};
use crate::base::html::Entry;
use serde_json::json;

/// The dump object of a declaration: its name, kind, docs and modifiers, its supertypes by role,
/// and where it was declared and exported.
pub(super) fn render_decl(e: &Entry<Sig>) -> Obj {
    let mut o = Obj::new();
    o.insert("name".into(), json!(e.name));
    o.insert("kind".into(), json!(e.kind));
    common(&mut o, e);
    for l in &e.labels {
        o.insert(l.clone(), json!(true));
    }
    for (role, key) in [
        (Role::Implements, "implements"),
        (Role::Mixins, "mixins"),
        (Role::On, "on"),
    ] {
        let items = supers(e, role);
        if !items.is_empty() {
            o.insert(key.into(), json!(items));
        }
    }
    if let Some(s) = supers(e, Role::Extends).first() {
        o.insert("extends".into(), json!(s));
    }
    if let Some(d) = &e.sig.declared {
        o.insert("declaredIn".into(), json!(d.declared_in));
        o.insert("exportedAs".into(), json!(d.exported_as));
    }
    o
}

/// The bases of `e` that play `role`.
fn supers(e: &Entry<Sig>, role: Role) -> Vec<&String> {
    e.bases
        .iter()
        .zip(&e.sig.roles)
        .filter(|(_, r)| **r == role)
        .map(|(b, _)| b)
        .collect()
}

#[cfg(test)]
#[path = "render_decl.test.rs"]
mod tests;
