use super::*;
use crate::model::Kind;

#[test]
fn a_static_final_field_is_listed_when_the_input_has_no_constants_page() {
    let field = Symbol {
        modifiers: vec!["public".into(), "static".into(), "final".into()],
        ..Symbol::new("demo.Box#MAX", Kind::Field, "MAX")
    };
    let listed =
        |has_constants| Omits { has_constants }.apply(field.clone()).ext["html_omits"].to_string();
    assert!(listed(false).contains("constant_values"));
    assert!(!listed(true).contains("constant_values"));
}

#[test]
fn an_enum_constant_carries_its_position() {
    let m = Member {
        kind: MemberKind::EnumConstant,
        name: "RED".into(),
        ..Member::default()
    };
    let symbol = || Symbol::new("demo.Box#RED", Kind::EnumCase, "RED");
    assert_eq!(m.ext(Some(2)).apply(symbol()).ext["ordinal"], 2);
    assert!(!m.ext(None).apply(symbol()).ext.contains_key("ordinal"));
}
