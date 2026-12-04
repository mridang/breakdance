//! The entries the Dart dialect reads, and the dump lists they are filed under.

use super::super::json::Obj;
use crate::base::html::Entry;
use serde_json::Value;

/// Where a declaration page was read, and the name it is exported under.
pub(super) struct Declared {
    pub(super) declared_in: String,
    pub(super) exported_as: String,
}

/// What a member page says about its source: its owner, leading annotations and `factory` flag.
pub(super) struct Source {
    pub(super) owner: String,
    pub(super) annotations: Vec<String>,
    pub(super) factory: bool,
}

/// The signature of a Dart entry: its dump object, plus what its page adds to that object.
#[derive(Default)]
pub(super) struct Sig {
    pub(super) obj: Obj,
    pub(super) declared: Option<Declared>,
    pub(super) source: Option<Source>,
}

/// An entry of `kind` named by the `name` of its dump object, which is its signature.
pub(super) fn entry(kind: &'static str, o: Obj) -> Entry<Sig> {
    let name = o
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let sig = Sig {
        obj: o,
        declared: None,
        source: None,
    };
    let mut e = Entry::new(kind, name.clone(), vec![], sig);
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
