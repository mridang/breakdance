//! Builders that turn a snapshot into a changed one for the .NET rule tests.

use crate::common::rules::*;
use serde_json::Value;
use breakdance::model::Visibility as ModelVisibility;
use breakdance::model::*;

pub fn with_property(mut snap: Snapshot, setter: Value) -> Snapshot {
    let mut prop = copy_of(&snap, FETCH);
    prop.id = "Demo.Lib.Client#Name".into();
    prop.name = "Name".into();
    prop.kind = breakdance::model::Kind::Property;
    prop.signature = None;
    prop.ext.insert("setter".into(), setter);
    snap.symbols.push(prop);
    snap
}

/// The fixture with one extra public field named `LIMIT`, optionally `const` with a value.
pub fn with_field(modifiers: &[&str], value: Option<&str>) -> Snapshot {
    let mut field = Symbol::new(format!("{CLIENT}#LIMIT"), Kind::Field, "LIMIT");
    field.visibility = ModelVisibility::Public;
    field.parent = Some(CLIENT.into());
    field.modifiers = modifiers.iter().map(|m| (*m).to_owned()).collect();
    field.value = value.map(str::to_owned);
    let mut snap = fixture();
    snap.symbols.push(field);
    snap
}
