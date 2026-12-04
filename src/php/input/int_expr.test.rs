use super::*;

fn value(src: &str) -> Option<i64> {
    IntExpr::parse(src).and_then(|e| e.value())
}

#[test]
fn sums_and_differences_are_left_associative() {
    assert_eq!(value("2 - 5 - 1"), Some(-4));
    assert_eq!(value("101 + 5"), Some(106));
}

#[test]
fn multiplication_binds_tighter() {
    assert_eq!(value("2 + 3 * 4"), Some(14));
    assert_eq!(value("7 * 2 + 1"), Some(15));
    assert_eq!(value("-7 * 2 + 1"), None);
}

#[test]
fn bare_numbers_and_foreign_characters_are_not_expressions() {
    assert_eq!(value("42"), None);
    assert_eq!(value("12 x 3"), None);
    assert_eq!(value("Foo::BAR"), None);
}
