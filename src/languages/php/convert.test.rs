use super::*;

#[test]
fn keywords_and_numbers_render_as_php_source() {
    assert_eq!(Conversion::literal("\\null"), "null");
    assert_eq!(Conversion::literal("true"), "true");
    assert_eq!(Conversion::literal("-7"), "-7");
}

#[test]
fn other_text_is_single_quoted_with_escapes() {
    assert_eq!(Conversion::literal("it's \\x"), "'it\\'s \\\\x'");
}

#[test]
fn floats_keep_serde_json_text() {
    assert_eq!(Conversion::literal("1.0"), "1.0");
    assert_eq!(Conversion::literal("-0.0"), "-0.0");
    assert_eq!(Conversion::literal("2.5e3"), "2500.0");
    assert_eq!(Conversion::literal("1e15"), "1000000000000000.0");
    assert_eq!(Conversion::literal("1e16"), "1e+16");
    assert_eq!(Conversion::literal("1e-7"), "1e-7");
    assert_eq!(Conversion::literal("inf"), "null");
}

#[test]
fn sums_and_differences_are_left_associative() {
    assert_eq!(Conversion::sum("2 - 5 - 1"), Some(-4));
    assert_eq!(Conversion::sum("101 + 5"), Some(106));
}

#[test]
fn multiplication_binds_tighter() {
    assert_eq!(Conversion::sum("2 + 3 * 4"), Some(14));
    assert_eq!(Conversion::sum("7 * 2 + 1"), Some(15));
    assert_eq!(Conversion::sum("-7 * 2 + 1"), None);
}

#[test]
fn bare_numbers_and_foreign_characters_are_not_expressions() {
    assert_eq!(Conversion::sum("42"), None);
    assert_eq!(Conversion::sum("12 x 3"), None);
    assert_eq!(Conversion::sum("1 2"), None);
    assert_eq!(Conversion::sum("Foo::BAR"), None);
    assert_eq!(Conversion::sum("9223372036854775807 + 1"), None);
}

#[test]
fn a_class_is_kept_once_per_name_in_any_case() {
    let (kept, later) = Conversion::unique(vec!["A\\B", "C", "a\\b"], |s| s.to_string());
    assert_eq!(kept, vec!["A\\B", "C"]);
    assert_eq!(later, vec!["a\\b"]);
}
