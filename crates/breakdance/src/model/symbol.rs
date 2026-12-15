//! A declared symbol, its location and its deprecation status.

use super::kind::{Kind, Visibility};
use super::signature::Signature;
use super::types::{Supertype, TypeParam, TypeRef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// A declared symbol: a type, a callable, a field or a member.
pub struct Symbol {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// `id` of the containing symbol, if any.
    pub parent: Option<String>,
    pub visibility: Visibility,
    /// Lowercase modifier words as the language spells them: `static`, `final`, `abstract`,
    /// `readonly`, `async`, `sealed`, `override`, `const`, ...
    pub modifiers: Vec<String>,
    pub type_params: Vec<TypeParam>,
    /// extends / implements / conforms-to / mixes-in.
    pub supertypes: Vec<Supertype>,
    /// Callables only.
    pub signature: Option<Signature>,
    /// Fields, properties, constants, aliases (the aliased type).
    pub ty: Option<TypeRef>,
    /// Constant value or enum value, as source text.
    pub value: Option<String>,
    pub deprecated: Option<Deprecation>,
    /// Marked internal / hidden by the language's own convention (`@internal`, doc(hidden), ...).
    pub internal: bool,
    pub docs: Option<String>,
    pub annotations: Vec<String>,
    /// Where the declaration starts, relative to the project root.
    #[serde(default)]
    pub location: Option<Location>,
    /// Language-specific extras with no shared slot.
    pub ext: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
/// Where a declaration starts: a file, and the line when it is known.
pub struct Location {
    /// Path relative to the project root, `/` separated.
    pub file: String,
    /// 1-based line, or none when the source names only the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Whether the path was read from a full source link, so it already starts at the
    /// repository root.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub linked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// Deprecation details a language reports for a symbol.
pub struct Deprecation {
    pub message: Option<String>,
    pub since: Option<String>,
    pub for_removal: bool,
}

impl Symbol {
    /// Minimal constructor; adapters fill the rest.
    pub fn new(id: impl Into<String>, kind: Kind, name: impl Into<String>) -> Self {
        Symbol {
            id: id.into(),
            kind,
            name: name.into(),
            parent: None,
            visibility: Visibility::Unknown,
            modifiers: vec![],
            type_params: vec![],
            supertypes: vec![],
            signature: None,
            ty: None,
            value: None,
            deprecated: None,
            internal: false,
            docs: None,
            annotations: vec![],
            location: None,
            ext: BTreeMap::new(),
        }
    }
}

#[cfg(test)]
#[path = "symbol.test.rs"]
mod tests;
