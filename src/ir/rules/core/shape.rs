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
    relations: Vec<(String, String)>,
    type_params: Vec<TypeParam>,
    attributes: BTreeMap<String, String>,
    supertype_names: BTreeSet<String>,
    supertypes_in_order: Vec<String>,
    supertype_relations: Vec<(String, String)>,
}

impl Shape {
    /// Creates a shape from the modifier keywords, the `(relation, type)` supertype pairs in
    /// position order, the type parameters in position order and the attribute values by key.
    pub(crate) fn new(
        modifiers: BTreeSet<String>,
        relations: Vec<(String, String)>,
        type_params: Vec<TypeParam>,
        attributes: BTreeMap<String, String>,
    ) -> Self {
        Self {
            modifiers,
            supertypes: relations.iter().cloned().collect(),
            relations,
            type_params,
            attributes,
            supertype_names: BTreeSet::new(),
            supertypes_in_order: Vec::new(),
            supertype_relations: Vec::new(),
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

    /// The same shape with the name of each supertype in position order, repeats kept: the
    /// qualified name it resolves to, or its written text when it does not resolve.
    pub(crate) fn with_supertypes_in_order(self, supertypes_in_order: Vec<String>) -> Self {
        Self {
            supertypes_in_order,
            ..self
        }
    }

    /// The same shape with the relation and name of each supertype in position order, repeats
    /// kept: the relation word, then the qualified name it resolves to or its written text.
    pub(crate) fn with_supertype_relations(
        self,
        supertype_relations: Vec<(String, String)>,
    ) -> Self {
        Self {
            supertype_relations,
            ..self
        }
    }

    /// The name of each supertype in position order, as `with_supertypes_in_order` gave them.
    pub(crate) fn supertypes_in_order(&self) -> &[String] {
        &self.supertypes_in_order
    }

    /// The relation word and name of each supertype in position order, as
    /// `with_supertype_relations` gave them.
    pub(crate) fn supertype_relations(&self) -> &[(String, String)] {
        &self.supertype_relations
    }

    /// Whether the symbol carries the modifier keyword as the language wrote it.
    pub(crate) fn has_modifier(&self, word: &str) -> bool {
        self.modifiers.contains(word)
    }

    /// The modifier keywords of the symbol, sorted.
    pub(crate) fn modifiers(&self) -> &BTreeSet<String> {
        &self.modifiers
    }

    /// The written types the symbol relates to through this relation word, such as `extends`,
    /// in position order.
    pub(crate) fn related(&self, relation: &str) -> Vec<&str> {
        self.relations
            .iter()
            .filter(|(word, _)| word == relation)
            .map(|(_, text)| text.as_str())
            .collect()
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
