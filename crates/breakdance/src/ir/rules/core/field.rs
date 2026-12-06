//! The fields of a symbol that make up its API, and how two versions of one symbol differ in them.
//!
//! Every language's documentation is read into the same symbol fields: kind, visibility, type,
//! return type, value, parameters, modifiers, supertypes and type parameters. Comparing those
//! fields, and nothing else, is what lets one comparison serve every language.

use super::param::Param;
use super::symbol::Symbol;
use std::collections::BTreeSet;

/// One API field of a symbol. Parameters are named by their position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Field {
    /// The kind of declaration, such as function, class or property.
    Kind,
    /// The declared visibility.
    Visibility,
    /// The declared type of a property, constant, variable or type alias.
    Type,
    /// The return type of a callable.
    Returns,
    /// The value of a constant or enum case.
    Value,
    /// A parameter that only the new version has.
    ParamAdded(i64),
    /// A parameter that only the old version has.
    ParamRemoved(i64),
    /// The type of a parameter.
    ParamType(i64),
    /// The default value of a parameter.
    ParamDefault(i64),
    /// Whether a parameter is optional, variadic or passed some other way.
    ParamPassing(i64),
    /// A modifier, such as `static` or `final`, that only the new version has.
    ModifierAdded,
    /// A modifier that only the old version has.
    ModifierRemoved,
    /// A supertype that only the new version has.
    SupertypeAdded,
    /// A supertype that only the old version has.
    SupertypeRemoved,
    /// The type parameters and their bounds.
    TypeParams,
}

/// One field that differs between the old and the new version of a symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FieldChange {
    field: Field,
    before: String,
    after: String,
}

impl FieldChange {
    /// A change of `field` from `before` to `after`.
    pub(crate) fn new(field: Field, before: impl Into<String>, after: impl Into<String>) -> Self {
        Self {
            field,
            before: before.into(),
            after: after.into(),
        }
    }

    /// Every API field in which `old` and `new` differ, in a fixed order.
    pub(crate) fn between(old: &Symbol, new: &Symbol) -> Vec<FieldChange> {
        [
            Self::scalars(old, new),
            Self::params(old.params(), new.params()),
            Self::sets(
                old.shape().modifiers(),
                new.shape().modifiers(),
                Field::ModifierAdded,
                Field::ModifierRemoved,
            ),
            Self::sets(
                &Self::supertypes(old),
                &Self::supertypes(new),
                Field::SupertypeAdded,
                Field::SupertypeRemoved,
            ),
            Self::type_params(old, new),
        ]
        .concat()
    }

    /// The field that changed.
    pub(crate) fn field(&self) -> &Field {
        &self.field
    }

    /// The field's text in the old version, empty when it had none.
    pub(crate) fn before(&self) -> &str {
        &self.before
    }

    /// The field's text in the new version, empty when it has none.
    pub(crate) fn after(&self) -> &str {
        &self.after
    }

    /// The change in words, as a finding prints it.
    pub(crate) fn describe(&self) -> String {
        match &self.field {
            Field::ParamAdded(_) => format!("parameter {} was added", self.after),
            Field::ParamRemoved(_) => format!("parameter {} was removed", self.before),
            Field::ModifierAdded => format!("became {}", self.after),
            Field::ModifierRemoved => format!("is no longer {}", self.before),
            Field::SupertypeAdded => format!("now extends {}", self.after),
            Field::SupertypeRemoved => format!("no longer extends {}", self.before),
            field => format!(
                "{} changed: {} -> {}",
                Self::label(field),
                Self::or_none(&self.before),
                Self::or_none(&self.after)
            ),
        }
    }

    /// The name a finding uses for a field whose text changed.
    fn label(field: &Field) -> String {
        match field {
            Field::Kind => "kind".into(),
            Field::Visibility => "visibility".into(),
            Field::Type => "type".into(),
            Field::Returns => "return type".into(),
            Field::Value => "value".into(),
            Field::ParamType(at) => format!("parameter {} type", at + 1),
            Field::ParamDefault(at) => format!("parameter {} default", at + 1),
            Field::ParamPassing(at) => format!("parameter {} passing", at + 1),
            Field::TypeParams => "type parameters".into(),
            other => format!("{other:?}"),
        }
    }

    /// The text, or `none` when it is empty.
    fn or_none(text: &str) -> &str {
        if text.is_empty() { "none" } else { text }
    }

    /// The changes of the single-valued fields.
    fn scalars(old: &Symbol, new: &Symbol) -> Vec<FieldChange> {
        [
            (Field::Kind, old.source_kind(), new.source_kind()),
            (
                Field::Visibility,
                old.visibility_text().unwrap_or(""),
                new.visibility_text().unwrap_or(""),
            ),
            (Field::Type, old.written_type(), new.written_type()),
            (
                Field::Returns,
                old.returns().unwrap_or(""),
                new.returns().unwrap_or(""),
            ),
            (
                Field::Value,
                old.value_text().unwrap_or(""),
                new.value_text().unwrap_or(""),
            ),
        ]
        .into_iter()
        .filter(|(_, before, after)| before != after)
        .map(|(field, before, after)| FieldChange::new(field, before, after))
        .collect()
    }

    /// The changes of the parameters, matched by position.
    fn params(old: &[Param], new: &[Param]) -> Vec<FieldChange> {
        let positions: BTreeSet<i64> = old.iter().chain(new).map(Param::position).collect();
        positions
            .into_iter()
            .flat_map(|at| {
                let before = old.iter().find(|p| p.position() == at);
                let after = new.iter().find(|p| p.position() == at);
                Self::param(at, before, after)
            })
            .collect()
    }

    /// The changes of the parameter at one position.
    fn param(at: i64, before: Option<&Param>, after: Option<&Param>) -> Vec<FieldChange> {
        match (before, after) {
            (None, Some(added)) => vec![FieldChange::new(
                Field::ParamAdded(at),
                "",
                added.describe(),
            )],
            (Some(removed), None) => vec![FieldChange::new(
                Field::ParamRemoved(at),
                removed.describe(),
                "",
            )],
            (Some(old), Some(new)) => [
                (Field::ParamType(at), old.written_type(), new.written_type()),
                (
                    Field::ParamDefault(at),
                    old.default_text().unwrap_or(""),
                    new.default_text().unwrap_or(""),
                ),
                (
                    Field::ParamPassing(at),
                    &Self::passing(old)[..],
                    &Self::passing(new)[..],
                ),
            ]
            .into_iter()
            .filter(|(_, before, after)| before != after)
            .map(|(field, before, after)| FieldChange::new(field, before, after))
            .collect(),
            (None, None) => Vec::new(),
        }
    }

    /// How a parameter is passed, in words: its kind, and `optional` when it may be left out.
    fn passing(param: &Param) -> String {
        let optional = if param.is_optional() { "optional" } else { "" };
        [param.kind(), optional]
            .into_iter()
            .filter(|word| !word.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// One change per word that only one of the two sets has.
    fn sets(
        old: &BTreeSet<String>,
        new: &BTreeSet<String>,
        added: Field,
        removed: Field,
    ) -> Vec<FieldChange> {
        let gained = new
            .difference(old)
            .map(|word| FieldChange::new(added.clone(), "", word.as_str()));
        let lost = old
            .difference(new)
            .map(|word| FieldChange::new(removed.clone(), word.as_str(), ""));
        gained.chain(lost).collect()
    }

    /// The supertypes of the symbol, each as its relation and name.
    fn supertypes(symbol: &Symbol) -> BTreeSet<String> {
        symbol
            .shape()
            .supertypes()
            .iter()
            .map(|(relation, name)| format!("{relation} {name}"))
            .collect()
    }

    /// The change of the type parameters, when their names or bounds differ.
    fn type_params(old: &Symbol, new: &Symbol) -> Vec<FieldChange> {
        let (before, after) = (Self::generics(old), Self::generics(new));
        (before != after)
            .then(|| FieldChange::new(Field::TypeParams, before, after))
            .into_iter()
            .collect()
    }

    /// The type parameters of the symbol in words, each with its bounds and its default.
    fn generics(symbol: &Symbol) -> String {
        symbol
            .shape()
            .type_params()
            .iter()
            .map(|param| {
                let head = match param.bounds() {
                    [] => param.name().to_string(),
                    bounds => format!("{}: {}", param.name(), bounds.join(" + ")),
                };
                match param.default() {
                    Some(default) => format!("{head} = {default}"),
                    None => head,
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[cfg(test)]
#[path = "field.test.rs"]
mod tests;
