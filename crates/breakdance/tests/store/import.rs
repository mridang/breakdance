use super::*;

const SAMPLE: &str = "tests/fixtures/rust/samples/leakdemo-html";

/// The HTML pages of a directory, sorted and concatenated the way `import` stores them.
fn html_bytes(rel: &str) -> Vec<u8> {
    let mut files: Vec<_> = std::fs::read_dir(path(rel))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    files.sort();
    files
        .iter()
        .flat_map(|p| std::fs::read(p).unwrap())
        .collect()
}

#[test]
fn stored_symbol_count_matches_the_snapshot() {
    let db = imported("count.db");
    let o = run(&["import", "rust", &path(SAMPLE)]);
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
    let input = html_bytes(SAMPLE);
    let c = rusqlite::Connection::open(&db).unwrap();
    let select = Query::select()
        .columns([Revision::RawBlob, Revision::Sha256])
        .from(Revision::Table)
        .and_where(Expr::col(Revision::Id).eq(1))
        .to_owned();
    let (blob, sha): (Vec<u8>, String) = c
        .query_row(&select.to_string(SqliteQueryBuilder), [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    assert_eq!(blob, input);
    assert_eq!(sha.len(), 64);
}

#[test]
fn a_second_import_is_a_new_revision() {
    let db = imported("two.db");
    let o = run(&[
        "import",
        "rust",
        &path("tests/fixtures/rust/samples/html"),
        "--db",
        &db,
    ]);
    assert_eq!(stdout(&o).trim(), "revision 2");
    assert_eq!(count(&db, &count_of(Revision::Table)), 2);
}
