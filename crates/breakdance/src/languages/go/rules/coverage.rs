//! The Go reading of the complete comparison: a change of alias, or of pointer receiver, that
//! leaves every Go caller working is safe here, the way the named Go rules judge it.

use super::type_params;
use crate::ir::rules::core::change::{Change, SymbolPair};
use crate::ir::rules::core::field::{Field, FieldChange};
use crate::ir::rules::core::symbol::Symbol;
use crate::ir::rules::core::unexplained::{Coverage, Generic};

/// Whether every type parameter of the pair keeps its name and default, and its constraint is the
/// same, widens to `any`, or only gains terms: every term the old union had is still in the new
/// one. A wider constraint admits every type the narrower one did, so no caller stops compiling.
pub(crate) fn constraints_widened(pair: SymbolPair<'_>) -> bool {
    let before = pair.old.shape().type_params();
    let after = pair.new.shape().type_params();
    before.len() == after.len()
        && before.iter().zip(after).all(|(b, a)| {
            let widened = a.bounds().iter().all(|bound| bound == "any")
                || b.bounds().iter().all(|bound| a.bounds().contains(bound));
            b.name() == a.name() && b.default() == a.default() && widened
        })
}

/// Whether the pair is a struct or interface that is now an alias of a type in another package,
/// the way a type moved to a new package leaves its old name behind. Every use of the old name
/// still compiles, so the change of kind and of type is not breaking.
pub(crate) fn moved_behind_alias(pair: SymbolPair<'_>) -> bool {
    let target = pair.new.written_type().rsplit('/').next().unwrap_or("");
    matches!(pair.old.source_kind(), "struct" | "interface")
        && pair.new.source_kind() == "type_alias"
        && pair.new.has_modifier("alias")
        && !pair.new.written_type().is_empty()
        && target.contains('.')
}

impl Go {
    /// Whether an interface that stopped embedding the interface in `removed` (a `relation name`
    /// text) has every method of it now, written out or through another embedded interface. The
    /// interface must be declared in the old version, so its methods are known: an embedded
    /// interface the pages do not show says nothing about what it required.
    fn still_provided(removed: &str, pair: SymbolPair<'_>, change: &Change) -> bool {
        let name = removed.split_once(' ').map_or(removed, |(_, name)| name);
        let declared = change.base().get(name).is_some_and(Symbol::is_interface);
        let required = change.base().interface_methods(name);
        let provided = change.head().interface_methods(pair.new.qualified());
        declared
            && pair.old.is_interface()
            && pair.new.is_interface()
            && !required.is_empty()
            && required.is_subset(&provided)
    }

    /// Whether a struct that stopped embedding the type in `removed` (a `relation name` text) has
    /// lost the embedded field too, or has it with another type. The field is a public member of
    /// the old struct, and its removal or its new type is reported on the field, so saying the
    /// same loss again as a removed parent would report one change twice.
    fn embedded_field_reported(removed: &str, pair: SymbolPair<'_>, change: &Change) -> bool {
        let name = removed.split_once(' ').map_or(removed, |(_, name)| name);
        let name = name.trim_start_matches('*');
        let name = name.split('[').next().unwrap_or(name);
        let field = name.rsplit('.').next().unwrap_or(name);
        let field = format!("{}.{field}", pair.old.qualified());
        let retyped = match (change.base().get(&field), change.head().get(&field)) {
            (Some(old), Some(new)) => old.written_type() != new.written_type(),
            _ => false,
        };
        pair.old.source_kind() == "struct"
            && pair.new.source_kind() == "struct"
            && change.base().is_public(&field)
            && (!change.head().declares(&field) || retyped)
    }
}

/// The Go coverage of the complete comparison. It pairs symbols by qualified name, as the named Go
/// rules do, and counts two changes as safe that the generic rules do not allow.
pub(crate) struct Go;

impl Coverage for Go {
    /// The members of a type that is now an alias of a type that declares them are not gone.
    fn removed(change: &Change) -> Vec<&Symbol> {
        let gone = change.unpublished_by_name();
        gone.into_iter()
            .filter(|symbol| !super::object_declaration_removed::carried_by_alias(change, symbol))
            .filter(|symbol| {
                !super::object_declaration_removed::carried_by_embedding(change, symbol)
            })
            .collect()
    }

    /// A finding that a type no longer implements an interface, gained a method, gained a field or
    /// has a field tag changed says nothing about its own methods and fields, so a method whose
    /// receiver changed is still reported on its own.
    fn explains_members(rule: &str) -> bool {
        !matches!(
            rule,
            "TYPE_INTERFACE_REMOVED"
                | "INTERFACE_METHOD_ADDED"
                | "STRUCT_FIELD_ADDED"
                | "STRUCT_UNKEYED_FIELD_ADDED"
                | "STRUCT_NOT_COMPARABLE"
                | "STRUCT_TAG_NAME_CHANGED"
                | "PROMOTED_FIELD_AMBIGUOUS"
        )
    }

    /// A rename of the type parameters leaves every caller working: the types and the type
    /// parameters are the same once each name is replaced by its position.
    fn safe_in(field: &FieldChange, pair: SymbolPair<'_>, change: &Change) -> bool {
        let (old, new) = ((change.base(), pair.old), (change.head(), pair.new));
        let same = |before: &str, after: &str| {
            type_params::same((old.0, old.1, before), (new.0, new.1, after))
        };
        let kept = match field.field() {
            Field::SupertypeRemoved => {
                Self::still_provided(field.before(), pair, change)
                    || Self::embedded_field_reported(field.before(), pair, change)
            }
            _ => false,
        };
        let renamed = match field.field() {
            Field::TypeParams => type_params::same_params(old, new),
            Field::Type | Field::Returns => same(field.before(), field.after()),
            Field::ParamType(_) => same(field.before(), field.after()),
            _ => false,
        };
        kept || renamed || Self::safe(field, pair)
    }

    /// A defined type that becomes an alias of the type it was defined from keeps every caller
    /// working, and so does a pointer receiver that becomes a value receiver: the value methods
    /// are in the method set of the pointer too. Every other change is judged by the generic rules.
    fn safe(field: &FieldChange, pair: SymbolPair<'_>) -> bool {
        match field.field() {
            Field::TypeParams if constraints_widened(pair) => true,
            Field::Kind | Field::Type if moved_behind_alias(pair) => true,
            Field::Value if pair.old.source_kind() == "variable" => true,
            Field::Type if super::member_type_changed::unknown_variable_type(pair) => true,
            Field::ModifierAdded if field.after() == "alias" => true,
            Field::ModifierRemoved if matches!(field.before(), "defined" | "pointer-receiver") => {
                true
            }
            _ => Generic::safe(field, pair),
        }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "coverage.test.rs"]
mod tests;
