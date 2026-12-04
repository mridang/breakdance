use super::*;

#[test]
fn scalars_render_as_php_source() {
    assert_eq!(Literal::Null.render(), "null");
    assert_eq!(Literal::Bool(true).render(), "true");
    assert_eq!(Literal::Int(-7).render(), "-7");
}

#[test]
fn strings_are_single_quoted_with_escapes() {
    assert_eq!(Literal::Str("it's \\x".into()).render(), "'it\\'s \\\\x'");
}

#[test]
fn floats_keep_serde_json_text() {
    assert_eq!(Literal::Float(1.0).render(), "1.0");
    assert_eq!(Literal::Float(-0.0).render(), "-0.0");
    assert_eq!(Literal::Float(2500.0).render(), "2500.0");
    assert_eq!(Literal::Float(1e15).render(), "1000000000000000.0");
    assert_eq!(Literal::Float(1e16).render(), "1e+16");
    assert_eq!(Literal::Float(1e-7).render(), "1e-7");
}
