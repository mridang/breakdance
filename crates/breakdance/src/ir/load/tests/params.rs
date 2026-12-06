use super::*;

#[test]
fn parameters_carry_kind_default_and_optional_and_keep_raw_kinds() {
    let mut snap = go_snapshot();
    let target = snap
        .symbols
        .iter()
        .position(|s| s.id == "example.com/lib.NewClient")
        .unwrap();
    let mut sig = model::Signature {
        params: vec![],
        returns: None,
        throws: vec![],
    };
    sig.params.push(model::Param {
        name: "rest".into(),
        kind: model::ParamKind::Variadic,
        ty: Some(TypeRef::text("string")),
        optional: false,
        default: None,
    });
    sig.params.push(model::Param {
        name: "cb".into(),
        kind: model::ParamKind::Block,
        ty: None,
        optional: true,
        default: Some("nil".into()),
    });
    snap.symbols[target].signature = Some(sig);
    let (conn, id) = loaded(&snap);
    let row = row_by_name(&conn, id, "example.com/lib.NewClient");
    let params = params_of(&conn, row.id).unwrap();
    assert_eq!(params.len(), 2);
    assert_eq!(params[0].param_kind, Some(ParamKind::VarPositional));
    assert_eq!(params[0].source_kind, "variadic");
    let rest_type = type_row(&conn, params[0].type_id.unwrap()).unwrap();
    assert_eq!(rest_type.text, "string");
    assert_eq!(params[0].default_text, None);
    assert!(!params[0].optional);
    assert_eq!(params[1].param_kind, None);
    assert_eq!(params[1].source_kind, "block");
    assert_eq!(params[1].type_id, None);
    assert_eq!(params[1].default_text.as_deref(), Some("nil"));
    assert!(params[1].optional);
}
