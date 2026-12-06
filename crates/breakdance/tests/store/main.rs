//! The persistent store, run through the built binary: `import --db`, `check --db`, `verify`.

mod check;
mod import;
mod verify;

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
    Command::new(env!("CARGO_BIN_EXE_breakdance"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn scratch_db(name: &str) -> String {
    let dir = std::env::temp_dir().join(format!("breakdance-store-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(name);
    let _ = std::fs::remove_file(&p);
    p.to_string_lossy().into_owned()
}

fn imported(name: &str) -> String {
    let db = scratch_db(name);
    let o = run(&[
        "import",
        "rust",
        &path("tests/fixtures/rust/samples/leakdemo-html"),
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
