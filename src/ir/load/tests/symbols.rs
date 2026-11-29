use super::*;

#[test]
fn python_other_kind_has_no_normalised_kind_but_keeps_its_word() {
    let (conn, id) = loaded(&python_snapshot());
    let rows = symbols_of(&conn, id).unwrap();
    assert_eq!(rows.len(), 22);
    let others: Vec<_> = rows.iter().filter(|r| r.source_kind == "other").collect();
    assert!(!others.is_empty());
    assert!(others.iter().all(|r| r.kind.is_none()));
}

#[test]
fn python_supertype_becomes_an_extends_relation_with_its_type() {
    let (conn, id) = loaded(&python_snapshot());
    let rows = symbols_of(&conn, id).unwrap();
    let with_relation: Vec<_> = rows
        .iter()
        .flat_map(|r| relations_of(&conn, r.id).unwrap())
        .collect();
    assert_eq!(with_relation.len(), 1);
    assert_eq!(with_relation[0].kind, Some(RelationKind::Extends));
    assert_eq!(with_relation[0].source_relation, "extends");
    assert_eq!(
        type_row(&conn, with_relation[0].type_id).unwrap().text,
        "Protocol"
    );
}

#[test]
fn unknown_visibility_keeps_null_and_the_raw_word() {
    let mut snap = go_snapshot();
    snap.symbols[0].visibility = model::Visibility::Unknown;
    let (conn, id) = loaded(&snap);
    let row = row_by_name(&conn, id, &snap.symbols[0].id);
    assert_eq!(row.visibility, None);
    assert_eq!(row.visibility_basis, None);
    assert_eq!(row.source_visibility, "unknown");
}

#[test]
fn the_modifier_list_keeps_every_raw_word_in_order() {
    let mut snap = go_snapshot();
    snap.symbols[0].modifiers = vec!["static".into(), "const".into(), "non-sealed".into()];
    let (conn, id) = loaded(&snap);
    let row = row_by_name(&conn, id, &snap.symbols[0].id);
    let mods = modifiers_of(&conn, row.id).unwrap();
    let raw: Vec<_> = mods.iter().map(|m| m.source_keyword.as_str()).collect();
    assert_eq!(raw, ["static", "const", "non-sealed"]);
    assert_eq!(mods[0].modifier, Some(Modifier::Static));
    assert_eq!(mods[1].modifier, None);
    assert_eq!(mods[2].modifier, Some(Modifier::NonSealed));
}
