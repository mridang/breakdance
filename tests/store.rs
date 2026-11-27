//! The persistent store, run through the built binary: `import --db`, `check --db`, `verify`.

use sea_query::{Expr, ExprTrait, Func, Iden, Query, SelectStatement, SqliteQueryBuilder};
use sea_query_rusqlite::RusqliteBinder;
use std::path::PathBuf;
use std::process::{Command, Output};

#[derive(Iden)]
enum Symbol {
    Table,
    RevisionId,
}

#[derive(Iden)]
enum Revision {
    Table,
    Id,
    RawBlob,
    #[iden = "sha256"]
    Sha256,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn path(rel: &str) -> String {
    root().join(rel).to_string_lossy().into_owned()
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_super-ast"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn scratch_db(name: &str) -> String {
    let dir = std::env::temp_dir().join(format!("super-ast-store-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    let _ = std::fs::remove_file(&p);
    p.to_string_lossy().into_owned()
}

fn imported(name: &str) -> String {
    let db = scratch_db(name);
    let o = run(&[
        "import",
        "java",
        &path("languages/java/fixtures/samples/leakdemo.json"),
        "--db",
        &db,
    ]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(stdout(&o).trim(), "revision 1");
    db
}

fn count(db: &str, select: &SelectStatement) -> i64 {
    let c = rusqlite::Connection::open(db).unwrap();
    let (sql, values) = select.build_rusqlite(SqliteQueryBuilder);
    c.query_row(&sql, &*values.as_params(), |r| r.get(0))
        .unwrap()
}

fn count_of(table: impl Iden + 'static) -> SelectStatement {
    Query::select()
        .expr(Func::count(Expr::col(sea_query::Asterisk)))
        .from(table)
        .to_owned()
}

#[test]
fn stored_symbol_count_matches_the_snapshot() {
    let db = imported("count.db");
    let o = run(&[
        "import",
        "java",
        &path("languages/java/fixtures/samples/leakdemo.json"),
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
    let input = std::fs::read(path("languages/java/fixtures/samples/leakdemo.json")).unwrap();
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
        "java",
        &path("languages/java/fixtures/samples/api-sample.json"),
        "--db",
        &db,
    ]);
    assert_eq!(stdout(&o).trim(), "revision 2");
    assert_eq!(count(&db, &count_of(Revision::Table)), 2);
}

#[test]
fn check_from_the_store_gives_the_same_findings_as_file_mode() {
    let db = imported("check.db");
    let stored = run(&[
        "check",
        "--db",
        &db,
        "--revision",
        "latest",
        "--format",
        "json",
    ]);
    let file = run(&[
        "check",
        &path("languages/java/fixtures/snapshots/leakdemo-java.json"),
        "--format",
        "json",
    ]);
    let strip = |o: &Output| {
        let mut v: Vec<serde_json::Value> = serde_json::from_str(&stdout(o)).unwrap();
        v.iter_mut().for_each(|f| {
            f.as_object_mut().unwrap().remove("snapshot");
        });
        v
    };
    assert_eq!(stored.status.code(), Some(1));
    assert_eq!(stored.status.code(), file.status.code());
    assert!(!strip(&stored).is_empty());
    assert_eq!(strip(&stored), strip(&file));
}

#[test]
fn check_revision_needs_a_known_revision_and_a_db() {
    let db = imported("rev.db");
    assert_eq!(
        run(&["check", "--db", &db, "--revision", "7"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(run(&["check", "--revision", "1"]).status.code(), Some(2));
}

#[test]
fn verify_names_the_unrepresented_json_keys_of_a_sample() {
    // A copy of the sample with one key the adapter has never heard of.
    let raw =
        std::fs::read_to_string(path("languages/java/fixtures/samples/leakdemo.json")).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&raw).unwrap();
    json["types"][0]["zz_unmapped_field"] = serde_json::json!("not stored");
    let copy = std::env::temp_dir().join("super-ast-verify-unmapped.json");
    std::fs::write(&copy, json.to_string()).unwrap();
    let o = run(&["verify", copy.to_str().unwrap(), "java"]);
    let out = stdout(&o);
    assert!(out.contains("JSON leaves unrepresented"), "{out}");
    assert!(out.contains("zz_unmapped_field"), "{out}");
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn verify_reads_a_stored_revision() {
    let db = imported("verify.db");
    let o = run(&["verify", "--db", &db, "--revision", "1"]);
    assert!(
        stdout(&o).starts_with("java (revision 1)"),
        "{}",
        stdout(&o)
    );
}
