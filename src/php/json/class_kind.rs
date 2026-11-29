//! The kind of a class-like entry of the dump, read from its `kind` field.

use super::input::*;
use crate::model::*;

/// The kind of one class-like entry. An unknown kind is recorded as unresolved and read as a class.
pub(crate) fn class_kind(c: &Class, unresolved: &mut Vec<Unresolved>) -> Kind {
    match c.kind.as_str() {
        "interface" => Kind::Interface,
        "trait" => Kind::Trait,
        "enum" => Kind::Enum,
        "class" => Kind::Class,
        other => {
            unresolved.push(Unresolved {
                symbol: Some(c.name.clone()),
                reason: format!("unknown class kind `{other}` mapped to class"),
            });
            Kind::Class
        }
    }
}
