//! What a symbol declares besides its name, type and signature: modifiers, supertypes, type
//! parameters and attributes.

use super::type_param::TypeParam;
use std::collections::{BTreeMap, BTreeSet};

/// The modifier keywords, supertypes, type parameters and attributes of one symbol. A rule set
/// that does not read them never asks; a symbol without any has an empty shape.
#[derive(Clone, Default)]
pub(crate) struct Shape {
    modifiers: BTreeSet<String>,
    supertypes: BTreeSet<(String, String)>,
    type_params: Vec<TypeParam>,
    attributes: BTreeMap<String, String>,
    supertype_names: BTreeSet<String>,
}

impl Shape {
    /// Creates a shape from the modifier keywords, the `(relation, type)` supertype pairs, the
    /// type parameters in position order and the attribute values by key.
    pub(crate) fn new(
        modifiers: BTreeSet<String>,
        supertypes: BTreeSet<(String, String)>,
        type_params: Vec<TypeParam>,
        attributes: BTreeMap<String, String>,
    ) -> Self {
        Self {
            modifiers,
            supertypes,
            type_params,
            attributes,
            supertype_names: BTreeSet::new(),
        }
    }

    /// The same shape with the names of its supertypes: each the qualified name the supertype
    /// resolves to, or its written text when it does not resolve.
    pub(crate) fn with_supertype_names(self, supertype_names: BTreeSet<String>) -> Self {
        Self {
            supertype_names,
            ..self
        }
    }

    /// Whether the symbol carries the modifier keyword as the language wrote it.
    pub(crate) fn has_modifier(&self, word: &str) -> bool {
        self.modifiers.contains(word)
    }

    /// The supertypes of the symbol as `(relation, written type)` pairs.
    pub(crate) fn supertypes(&self) -> &BTreeSet<(String, String)> {
        &self.supertypes
    }

    /// The names of the supertypes: each resolved qualified name, or the written text.
    pub(crate) fn supertype_names(&self) -> &BTreeSet<String> {
        &self.supertype_names
    }

    /// The type parameters of the symbol, in position order.
    pub(crate) fn type_params(&self) -> &[TypeParam] {
        &self.type_params
    }

    /// The names of the type parameters, in position order.
    pub(crate) fn type_param_names(&self) -> Vec<&str> {
        self.type_params.iter().map(TypeParam::name).collect()
    }

    /// The raw value of the attribute with this key, when the symbol has one.
    pub(crate) fn attribute(&self, key: &str) -> Option<&str> {
        self.attributes.get(key).map(String::as_str)
    }
}

#[cfg(test)]
#[path = "shape.test.rs"]
mod tests;
