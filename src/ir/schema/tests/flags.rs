use super::*;

#[test]
fn a_flag_column_refuses_values_other_than_zero_and_one() {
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
            "function".into(),
            "public".into(),
            "f".into(),
            "p.f".into(),
            2i64.into(),
            0i64.into(),
            0i64.into(),
        ]);
    assert!(db::exec(&conn, &insert).is_err());
}
