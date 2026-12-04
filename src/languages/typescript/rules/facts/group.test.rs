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
