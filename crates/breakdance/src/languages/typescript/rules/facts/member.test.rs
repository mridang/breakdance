//! Unit tests for `member`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::query::symbol_row::SymbolRow;

fn symbol(visibility: &str) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "Store.load".into(),
        name: "load".into(),
        kind: Some("Method".into()),
        source_kind: "method".into(),
        visibility: Some(visibility.into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: Some("Store".into()),
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    Symbol::new(row, None, false, Vec::new())
}

#[test]
fn each_visibility_word_is_declared_on_its_own_only() {
    let protected = symbol("protected");
    assert!(protected.is_declared_protected());
    assert!(!protected.is_declared_public());
    assert!(!protected.is_declared_private());
    assert!(symbol("private").is_declared_private());
    assert!(!symbol("public").is_declared_protected());
}
