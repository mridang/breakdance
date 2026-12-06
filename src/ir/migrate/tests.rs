use super::*;

fn versions(conn: &Connection) -> Vec<(i64, String)> {
    let mut q = Query::select();
    q.columns([SchemaVersion::Version, SchemaVersion::Name])
        .from(SchemaVersion::Table)
        .order_by(SchemaVersion::Version, sea_query::Order::Asc);
    db::fetch(conn, &q, |row| Ok((row.get(0)?, row.get(1)?))).unwrap()
}

#[test]
fn a_fresh_database_gets_every_migration_recorded_once() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    migrate(&mut conn).unwrap();
    assert_eq!(versions(&conn), vec![(1, "create_ir_tables".to_string())]);
    assert_eq!(current_version(&conn).unwrap(), latest());
}

#[test]
fn a_database_from_a_newer_binary_is_refused_and_left_alone() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate(&mut conn).unwrap();
    let mut future = Query::insert();
    future
        .into_table(SchemaVersion::Table)
        .columns([SchemaVersion::Version, SchemaVersion::Name])
        .values_panic([2i64.into(), "future".into()]);
    db::exec(&conn, &future).unwrap();
    let err = migrate(&mut conn).unwrap_err().to_string();
    assert!(err.contains("newer than this binary supports (1)"), "{err}");
    assert_eq!(current_version(&conn).unwrap(), 2);
}

#[test]
fn migrations_are_numbered_consecutively_from_one() {
    for (i, m) in MIGRATIONS.iter().enumerate() {
        assert_eq!(m.version, i as i64 + 1);
    }
}

#[test]
fn open_existing_refuses_a_missing_file_instead_of_creating_it() {
    let dir = std::env::temp_dir().join(format!("breakdance-migrate-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("missing.db");
    let _ = std::fs::remove_file(&path);
    assert!(open_existing(&path).is_err());
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(&dir);
}
