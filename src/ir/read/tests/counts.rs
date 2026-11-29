use super::*;

/// Every field of the snapshot has its rows: one row per item, counted per table.
pub(super) fn assert_counts(conn: &Connection, snap: &Snapshot) {
    let symbols = &snap.symbols;
    let sigs = || symbols.iter().filter_map(|s| s.signature.as_ref());
    assert_eq!(rows(conn, "ir_snapshot"), 1);
    assert_eq!(rows(conn, "ir_symbol"), symbols.len() as i64);
    assert_eq!(
        rows(conn, "ir_modifier"),
        symbols.iter().map(|s| s.modifiers.len()).sum::<usize>() as i64
    );
    assert_eq!(
        rows(conn, "ir_relation"),
        symbols.iter().map(|s| s.supertypes.len()).sum::<usize>() as i64
    );
    assert_eq!(rows(conn, "ir_signature"), sigs().count() as i64);
    assert_eq!(
        rows(conn, "ir_param"),
        sigs().map(|sig| sig.params.len()).sum::<usize>() as i64
    );
    assert_eq!(
        rows(conn, "ir_throws"),
        sigs().map(|sig| sig.throws.len()).sum::<usize>() as i64
    );
    assert_eq!(
        rows(conn, "ir_type_param"),
        symbols.iter().map(|s| s.type_params.len()).sum::<usize>() as i64
    );
    assert_eq!(
        rows(conn, "ir_type_param_bound"),
        symbols
            .iter()
            .flat_map(|s| &s.type_params)
            .map(|tp| tp.bounds.len())
            .sum::<usize>() as i64
    );
    assert_eq!(rows(conn, "ir_type"), type_refs(snap) as i64);
    assert_eq!(
        rows(conn, "ir_attribute"),
        symbols
            .iter()
            .map(|s| s.annotations.len() + s.ext.len())
            .sum::<usize>() as i64
    );
    assert_eq!(rows(conn, "ir_unresolved"), snap.unresolved.len() as i64);
}

#[test]
fn the_fixtures_fill_every_table_with_one_row_per_item() {
    for text in [GO, PYTHON] {
        let snap = parse(text);
        let mut conn = Connection::open_in_memory().unwrap();
        load(&mut conn, &snap).unwrap();
        assert_counts(&conn, &snap);
    }
}
