use super::*;

#[test]
fn annotations_and_extras_become_attributes_with_their_raw_value() {
    let mut snap = go_snapshot();
    snap.symbols[0].annotations = vec!["@Deprecated".into()];
    let with_ext = snap.symbols.iter().position(|s| !s.ext.is_empty()).unwrap();
    let (conn, id) = loaded(&snap);
    let attrs = attributes_of(&conn, row_by_name(&conn, id, &snap.symbols[0].id).id).unwrap();
    assert!(
        attrs
            .iter()
            .any(|a| a.key == "annotation" && a.value == "@Deprecated")
    );
    let row = row_by_name(&conn, id, &snap.symbols[with_ext].id);
    let attrs = attributes_of(&conn, row.id).unwrap();
    assert!(attrs.iter().any(|a| a.key.starts_with("ext.")));
}
