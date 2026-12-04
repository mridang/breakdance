use super::*;

#[test]
fn empty_text_has_no_type() {
    assert!(Ty::from_text("").is_none());
}

#[test]
fn question_mark_and_null_member_are_nullable() {
    assert!(Ty::from_text("?int").unwrap().nullable);
    assert!(Ty::from_text("int|null").unwrap().nullable);
    assert!(!Ty::from_text("int|string").unwrap().nullable);
}
