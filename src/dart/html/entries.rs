//! The entries the Dart dialect reads, and the dump lists they are filed under.

use super::super::json::Obj;
use crate::base::html::Entry;
use serde_json::Value;

/// An entry of `kind` named by the `name` of its dump object, which is its signature.
pub(super) fn entry(kind: &'static str, o: Obj) -> Entry<Obj> {
    let name = o
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let mut e = Entry::new(kind, name.clone(), vec![], o);
    e.name = name;
    e
}

/// The dump list of declarations a declaration kind is filed under, or none for a member kind.
pub(super) fn section(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "class" => "classes",
        "mixin" => "mixins",
        "enum" => "enums",
        "extension" => "extensions",
        "extension-type" => "extensionTypes",
        _ => return None,
    })
}

/// The dump list a member kind is filed under, in a declaration or in the library.
pub(super) fn list(kind: &str) -> &'static str {
    match kind {
        "constructor" => "constructors",
        "method" => "methods",
        "getter" => "getters",
        "setter" => "setters",
        "field" => "fields",
        "constant" => "constants",
        "function" => "functions",
        "typedef" => "typedefs",
        _ => "variables",
    }
}

#[cfg(test)]
#[path = "entries.test.rs"]
mod tests;
