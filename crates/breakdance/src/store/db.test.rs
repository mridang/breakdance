use super::*;

/// What SQLite stores for one bound value.
fn stored(value: Value) -> rusqlite::types::Value {
    let conn = Connection::open_in_memory().unwrap();
    conn.query_row("SELECT ?1", [Bound(value)], |row| row.get(0))
        .unwrap()
}

#[test]
fn integers_and_booleans_are_stored_as_integers() {
    assert_eq!(
        stored(Value::BigInt(Some(7))),
        rusqlite::types::Value::Integer(7)
    );
    assert_eq!(
        stored(Value::Bool(Some(true))),
        rusqlite::types::Value::Integer(1)
    );
}

#[test]
fn text_enums_and_chars_are_stored_as_text() {
    assert_eq!(
        stored(Value::String(Some("a".into()))),
        rusqlite::types::Value::Text("a".into())
    );
    assert_eq!(
        stored(Value::Char(Some('x'))),
        rusqlite::types::Value::Text("x".into())
    );
}

#[test]
fn bytes_are_stored_as_a_blob() {
    assert_eq!(
        stored(Value::Bytes(Some(vec![1, 2]))),
        rusqlite::types::Value::Blob(vec![1, 2])
    );
}

#[test]
fn a_missing_value_is_stored_as_null() {
    assert_eq!(stored(Value::String(None)), rusqlite::types::Value::Null);
    assert_eq!(stored(Value::BigInt(None)), rusqlite::types::Value::Null);
}

#[test]
fn a_built_statement_runs_with_its_bound_values() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute("CREATE TABLE t (name TEXT)", []).unwrap();
    let insert = sea_query::Query::insert()
        .into_table(sea_query::Alias::new("t"))
        .columns([sea_query::Alias::new("name")])
        .values_panic(["kept".into()])
        .to_owned();
    assert_eq!(exec(&conn, &insert).unwrap(), 1);
    let select = sea_query::Query::select()
        .column(sea_query::Alias::new("name"))
        .from(sea_query::Alias::new("t"))
        .to_owned();
    let names = fetch(&conn, &select, |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(names, ["kept"]);
}

#[test]
fn an_unsigned_value_beyond_i64_is_refused() {
    let conn = Connection::open_in_memory().unwrap();
    let result: rusqlite::Result<i64> = conn.query_row(
        "SELECT ?1",
        [Bound(Value::BigUnsigned(Some(u64::MAX)))],
        |row| row.get(0),
    );
    assert!(result.is_err());
}
