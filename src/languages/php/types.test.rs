use super::*;

#[test]
fn splits_outside_brackets() {
    assert_eq!(
        depth_parts("array<int|string>|null", '|'),
        vec!["array<int|string>", "null"]
    );
}

#[test]
fn keeps_empty_parts_and_trims_the_rest() {
    assert_eq!(depth_parts("int||string", '|'), vec!["int", "", "string"]);
    assert_eq!(depth_parts(" int , string ", ','), vec!["int", "string"]);
    assert_eq!(depth_parts("", '|'), vec![""]);
}

#[test]
fn quotes_are_not_literals() {
    assert_eq!(depth_parts("'a|b'|int", '|'), vec!["'a", "b'", "int"]);
}
