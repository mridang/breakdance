use super::*;

#[test]
fn type_ends_at_the_first_whitespace_outside_brackets() {
    assert_eq!(
        DocTag::split_type("array<int, string> $items the list"),
        (
            "array<int, string>".to_string(),
            "$items the list".to_string()
        )
    );
    assert_eq!(
        DocTag::split_type("int|null  $x"),
        ("int|null".to_string(), "$x".to_string())
    );
}

#[test]
fn a_type_without_a_remainder_has_an_empty_remainder() {
    assert_eq!(
        DocTag::split_type("string"),
        ("string".to_string(), String::new())
    );
}

#[test]
fn quotes_are_not_literals_in_a_tag_body() {
    assert_eq!(
        DocTag::split_type("'a b' x"),
        ("'a".to_string(), "b' x".to_string())
    );
}
