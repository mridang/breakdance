use super::*;

#[test]
fn stored_symbol_count_matches_the_snapshot() {
    let db = imported("count.db");
    let o = run(&[
        "import",
        "dart",
        &path("tests/fixtures/dart/samples/leakdemo.json"),
    ]);
    let snap: serde_json::Value = serde_json::from_str(&stdout(&o)).unwrap();
    let want = snap["symbols"].as_array().unwrap().len() as i64;
    assert!(want > 0);
    assert_eq!(
        count(
            &db,
            count_of(Symbol::Table).and_where(Expr::col(Symbol::RevisionId).eq(1))
        ),
        want
    );
}

#[test]
fn raw_blob_is_byte_equal_to_the_input_and_hashed() {
    let db = imported("raw.db");
    let input = std::fs::read(path("tests/fixtures/dart/samples/leakdemo.json")).unwrap();
    let c = rusqlite::Connection::open(&db).unwrap();
    let (sql, values) = Query::select()
        .columns([Revision::RawBlob, Revision::Sha256])
        .from(Revision::Table)
        .and_where(Expr::col(Revision::Id).eq(1))
        .build_rusqlite(SqliteQueryBuilder);
    let (blob, sha): (Vec<u8>, String) = c
        .query_row(&sql, &*values.as_params(), |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!(blob, input);
    assert_eq!(sha.len(), 64);
}

#[test]
fn a_second_import_is_a_new_revision() {
    let db = imported("two.db");
    let o = run(&[
        "import",
        "dart",
        &path("tests/fixtures/dart/samples/fixture-features.json"),
        "--db",
        &db,
    ]);
    assert_eq!(stdout(&o).trim(), "revision 2");
    assert_eq!(count(&db, &count_of(Revision::Table)), 2);
}
