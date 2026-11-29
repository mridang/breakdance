//! Unit tests for `group`, kept beside the private code they check.

use super::*;
use crate::ir::schema::SymbolRow;
use crate::ir::vocab::{SymbolKind, Visibility};

fn row(kind: SymbolKind) -> SymbolRow {
    SymbolRow {
        id: 1,
        snapshot_id: 1,
        kind: Some(kind),
        source_kind: format!("{kind:?}").to_lowercase(),
        visibility: Some(Visibility::Public),
        source_visibility: "public".into(),
        visibility_basis: None,
        parent_id: None,
        parent_name: None,
        name: "x".into(),
        qualified_name: "x".into(),
        file: None,
        line: None,
        type_id: None,
        value: None,
        docs: None,
        internal: false,
        deprecated: false,
        deprecation_message: None,
        deprecation_since: None,
        deprecation_for_removal: false,
    }
}

#[test]
fn group_table_matches_the_cozo_kinds() {
    assert_eq!(group_of(&row(SymbolKind::Method)), Some(Group::Callable));
    assert_eq!(
        group_of(&row(SymbolKind::Constructor)),
        Some(Group::Callable)
    );
    assert_eq!(group_of(&row(SymbolKind::Field)), Some(Group::Property));
    assert_eq!(
        group_of(&row(SymbolKind::EnumMember)),
        Some(Group::EnumCase)
    );
    assert_eq!(group_of(&row(SymbolKind::Event)), None);
    let mut other = row(SymbolKind::Method);
    other.kind = None;
    other.source_kind = "other".into();
    assert_eq!(group_of(&other), Some(Group::Namespace));
}
