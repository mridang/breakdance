//! Unit tests for `group`, kept beside the private code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::vocab::SymbolKind;

fn row(kind: SymbolKind) -> SymbolRow {
    SymbolRow {
        id: 1,
        qualified: "x".into(),
        name: "x".into(),
        kind: Some(kind.as_str().into()),
        source_kind: format!("{kind:?}").to_lowercase(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    }
}

fn group(row: SymbolRow) -> Option<Group> {
    Group::of(&Symbol::new(row, None, false, Vec::new()))
}

#[test]
fn group_table_matches_the_cozo_kinds() {
    assert_eq!(group(row(SymbolKind::Method)), Some(Group::Callable));
    assert_eq!(group(row(SymbolKind::Constructor)), Some(Group::Callable));
    assert_eq!(group(row(SymbolKind::Field)), Some(Group::Property));
    assert_eq!(group(row(SymbolKind::EnumMember)), Some(Group::EnumCase));
    assert_eq!(group(row(SymbolKind::Event)), None);
    let other = SymbolRow {
        kind: None,
        source_kind: "other".into(),
        ..row(SymbolKind::Method)
    };
    assert_eq!(group(other), Some(Group::Namespace));
}

/// A symbol of the kind whose shape records the given attribute as the importer does.
fn with_attribute(kind: SymbolKind, key: &str, value: &str) -> Symbol {
    let attributes = std::collections::BTreeMap::from([(key.to_string(), value.to_string())]);
    let shape = crate::ir::rules::core::shape::Shape::new(
        std::collections::BTreeSet::new(),
        Vec::new(),
        Vec::new(),
        attributes,
    );
    Symbol::new(row(kind), None, false, Vec::new()).with_shape(shape)
}

#[test]
fn a_variable_or_alias_typed_by_an_object_literal_is_a_container() {
    let object = "ext.object_literal";
    let value = with_attribute(SymbolKind::Variable, object, "true");
    assert_eq!(Group::of(&value), Some(Group::Namespace));
    let alias = with_attribute(SymbolKind::TypeAlias, object, "true");
    assert_eq!(Group::of(&alias), Some(Group::Interface));
    let plain = Symbol::new(row(SymbolKind::Variable), None, false, Vec::new());
    assert_eq!(Group::of(&plain), Some(Group::Value));
    let union = Symbol::new(row(SymbolKind::TypeAlias), None, false, Vec::new());
    assert_eq!(Group::of(&union), Some(Group::TypeAlias));
}
