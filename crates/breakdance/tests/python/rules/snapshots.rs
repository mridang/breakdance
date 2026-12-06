//! Snapshot edits for the Python rule tests: an import alias, an `extends` base, and a snapshot
//! with one symbol removed.

use super::testing::public;
use breakdance::model::*;

/// An import alias `parent.name` whose resolved target is `target`, as the adapter emits it.
pub fn alias(name: &str, parent: &str, target: &str) -> Symbol {
    let mut s = public(
        Symbol::new(format!("{parent}.{name}"), Kind::Other, name),
        Some(parent),
    );
    s.ext
        .insert("alias_of".into(), serde_json::Value::from(target));
    s
}

/// An `extends` supertype written as `text`.
pub fn base(text: &str) -> Supertype {
    Supertype {
        relation: "extends".into(),
        ty: TypeRef::text(text),
    }
}

/// The snapshot with one symbol removed by id.
pub fn without(snap: &Snapshot, id: &str) -> Snapshot {
    let mut out = snap.clone();
    out.symbols.retain(|s| s.id != id);
    assert_eq!(out.symbols.len() + 1, snap.symbols.len(), "{id} not found");
    out
}
