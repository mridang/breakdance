use super::*;

#[test]
fn a_stored_kind_outside_the_vocabulary_is_an_error_on_read() {
    let conn = fresh();
    let mut insert = Query::insert();
    insert
        .into_table(IrSnapshot::Table)
        .columns([
            IrSnapshot::Language,
            IrSnapshot::Package,
            IrSnapshot::Tool,
            IrSnapshot::SchemaVersion,
        ])
        .values_panic(["go".into(), "p".into(), "t".into(), 1i64.into()]);
    db::exec(&conn, &insert).unwrap();

    let mut insert = Query::insert();
    insert
        .into_table(IrSymbol::Table)
        .columns([
            IrSymbol::SnapshotId,
            IrSymbol::Kind,
            IrSymbol::SourceKind,
            IrSymbol::SourceVisibility,
            IrSymbol::Name,
            IrSymbol::QualifiedName,
            IrSymbol::Internal,
            IrSymbol::Deprecated,
            IrSymbol::DeprecationForRemoval,
        ])
        .values_panic([
            1i64.into(),
            "Bogus".into(),
            "function".into(),
            "public".into(),
            "f".into(),
            "p.f".into(),
            0i64.into(),
            0i64.into(),
            0i64.into(),
        ]);
    db::exec(&conn, &insert).unwrap();
    assert!(symbols_of(&conn, 1).is_err());
}
