//! Unit tests for `public_api`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;

fn row(id: i64, visibility: &str, parent: Option<(i64, &str)>) -> SymbolRow {
    SymbolRow {
        id,
        qualified: format!("pkg.{id}"),
        name: format!("{id}"),
        kind: None,
        source_kind: "method".into(),
        visibility: Some(visibility.into()),
        internal: false,
        deprecated: false,
        parent_id: parent.map(|(id, _)| id),
        parent_name: parent.map(|(_, name)| name.to_string()),
        value: None,
        type_text: None,
        file: None,
        line: None,
    }
}

#[test]
fn a_public_symbol_at_top_level_is_public_api() {
    let api = PublicApi::from_rows(&[row(1, "public", None)]);
    assert!(api.contains(1));
}

#[test]
fn a_public_member_of_a_private_type_is_not_public_api() {
    let rows = [
        row(1, "private", None),
        row(2, "public", Some((1, "pkg.1"))),
    ];
    let api = PublicApi::from_rows(&rows);
    assert!(!api.contains(1));
    assert!(!api.contains(2));
}
