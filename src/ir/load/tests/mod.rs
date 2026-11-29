use crate::ir::vocab::{
    Modifier, ParamKind, RelationKind, SymbolKind, Visibility, VisibilityBasis,
};
use crate::model::{self, Snapshot, TypeRef};

mod attributes;
mod mapping;
mod params;
mod rows;
mod symbols;

use super::*;
use crate::ir::schema::{
    attributes_of, modifiers_of, params_of, relations_of, symbols_of, type_row,
};

const GO: &str = include_str!("../../../../tests/fixtures/go/snapshots/leakdemo-go.json");
const PYTHON: &str =
    include_str!("../../../../tests/fixtures/python/snapshots/leakdemo-python.json");

fn go_snapshot() -> Snapshot {
    serde_json::from_str(GO).unwrap()
}

fn python_snapshot() -> Snapshot {
    serde_json::from_str(PYTHON).unwrap()
}

fn loaded(snapshot: &Snapshot) -> (Connection, i64) {
    let mut conn = Connection::open_in_memory().unwrap();
    let id = load(&mut conn, snapshot).unwrap();
    (conn, id)
}

fn row_by_name(conn: &Connection, id: i64, qualified: &str) -> crate::ir::schema::SymbolRow {
    symbols_of(conn, id)
        .unwrap()
        .into_iter()
        .find(|r| r.qualified_name == qualified)
        .unwrap_or_else(|| panic!("no row {qualified}"))
}

#[test]
fn loading_applies_migrations_to_a_fresh_database() {
    let (conn, _) = loaded(&go_snapshot());
    assert_eq!(migrate::current_version(&conn).unwrap(), migrate::latest());
}
