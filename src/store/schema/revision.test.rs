//! Unit tests for `revision`, kept beside the code they check.

use super::*;

/// The column names of the `symbol` table.
fn symbol_columns(conn: &Connection) -> Vec<String> {
    let statement = conn
        .prepare("SELECT name FROM pragma_table_info('symbol') ORDER BY cid")
        .unwrap();
    let rows = { statement }
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<String>>>()
        .unwrap();
    rows
}

#[test]
fn a_symbol_table_made_before_locations_gains_the_location_columns() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("CREATE TABLE symbol (revision_id INTEGER, position INTEGER)")
        .unwrap();
    Locations::add_columns(&conn).unwrap();
    Locations::add_columns(&conn).unwrap();
    assert_eq!(
        symbol_columns(&conn),
        ["revision_id", "position", "file_pos", "line"]
    );
}

#[test]
fn a_new_symbol_table_refuses_a_line_without_a_file() {
    let conn = Connection::open_in_memory().unwrap();
    crate::store::schema::create(&conn).unwrap();
    let insert = "INSERT INTO symbol (revision_id, position, id, kind, visibility, name, \
        internal, has_signature, deprecated, deprecated_for_removal, file_pos, line) \
        VALUES (1, 0, 'a', 'function', 'public', 'a', 0, 0, 0, 0, NULL, 3)";
    assert!(conn.execute(insert, []).is_err());
}
