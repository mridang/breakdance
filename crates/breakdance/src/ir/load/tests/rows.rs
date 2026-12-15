use super::*;

#[test]
fn go_snapshot_loads_one_row_per_symbol_with_raw_words_kept() {
    let snap = go_snapshot();
    let (conn, id) = loaded(&snap);
    let header = crate::ir::schema::snapshot(&conn, id).unwrap().unwrap();
    assert_eq!(header.language, "go");
    assert_eq!(header.package, "example.com/lib");

    let rows = symbols_of(&conn, id).unwrap();
    assert_eq!(rows.len(), snap.symbols.len());

    let fetch = row_by_name(&conn, id, "example.com/lib.NewClient");
    assert_eq!(fetch.kind, Some(SymbolKind::Function));
    assert_eq!(fetch.source_kind, "function");
    assert_eq!(fetch.visibility, Some(Visibility::Public));
    assert_eq!(fetch.source_visibility, "public");
    assert_eq!(fetch.visibility_basis, Some(VisibilityBasis::Naming));
}

#[test]
fn location_becomes_file_and_line_columns() {
    let mut snap = go_snapshot();
    let target = snap
        .symbols
        .iter()
        .position(|s| s.id == "example.com/lib.NewClient")
        .unwrap();
    snap.symbols[target].location = Some(model::Location {
        linked: false,
        file: "client.go".into(),
        line: Some(12),
    });
    let (conn, id) = loaded(&snap);
    let row = row_by_name(&conn, id, "example.com/lib.NewClient");
    assert_eq!(row.file.as_deref(), Some("client.go"));
    assert_eq!(row.line, Some(12));
}

#[test]
fn parent_links_point_at_the_containing_symbol_row() {
    let (conn, id) = loaded(&go_snapshot());
    let method = row_by_name(&conn, id, "example.com/lib.Client.Fetch");
    let parent_row = symbols_of(&conn, id)
        .unwrap()
        .into_iter()
        .find(|r| Some(r.id) == method.parent_id)
        .unwrap();
    assert_eq!(parent_row.qualified_name, "example.com/lib.Client");
    assert_eq!(
        method.parent_name.as_deref(),
        Some("example.com/lib.Client")
    );
}

#[test]
fn go_pointer_receiver_is_kept_as_a_raw_word_with_no_normalised_modifier() {
    let (conn, id) = loaded(&go_snapshot());
    let rows = symbols_of(&conn, id).unwrap();
    let mut seen = 0;
    for row in &rows {
        for m in modifiers_of(&conn, row.id).unwrap() {
            if m.source_keyword == "pointer-receiver" {
                seen += 1;
                assert_eq!(m.modifier, None);
            }
        }
    }
    assert!(seen > 0);
}
