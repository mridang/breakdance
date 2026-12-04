use super::*;
use crate::model::Kind;

#[test]
fn a_static_final_field_is_listed_when_the_input_has_no_constants_page() {
    let field = Symbol {
        modifiers: vec!["public".into(), "static".into(), "final".into()],
        ..Symbol::new("demo.Box#MAX", Kind::Field, "MAX")
    };
    let listed = |s: &Symbol, has_constants| html_omits(s, has_constants)["html_omits"].to_string();
    assert!(listed(&field, false).contains("constant_values"));
    assert!(!listed(&field, true).contains("constant_values"));
}

#[test]
fn an_enum_constant_carries_its_position() {
    let m = Member {
        kind: MemberKind::EnumConstant,
        name: "RED".into(),
        ..Member::default()
    };
    assert_eq!(
        of_member(&m, Some(2))
            .get("ordinal")
            .and_then(Value::as_u64),
        Some(2)
    );
    assert!(!of_member(&m, None).contains_key("ordinal"));
}
