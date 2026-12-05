use super::*;
use crate::ir::rules::core::param::Param;

#[test]
fn a_private_member_is_never_api() {
    assert!(!PhpChange::exposed(Some(Visibility::Private), false));
    assert!(!PhpChange::exposed(Some(Visibility::Private), true));
}

#[test]
fn a_public_member_is_api_whatever_its_owner() {
    assert!(PhpChange::exposed(Some(Visibility::Public), false));
    assert!(PhpChange::exposed(Some(Visibility::Public), true));
}

#[test]
fn a_protected_member_is_api_only_when_its_class_can_be_extended() {
    assert!(PhpChange::exposed(Some(Visibility::Protected), false));
    assert!(!PhpChange::exposed(Some(Visibility::Protected), true));
}

#[test]
fn a_symbol_without_a_visibility_is_api() {
    assert!(PhpChange::exposed(None, false));
}

#[test]
fn a_wider_type_accepts_what_the_narrower_one_does() {
    assert!(PhpChange::accepts("int|string", "int"));
    assert!(PhpChange::accepts("?int", "int"));
    assert!(PhpChange::accepts("int|null", "?int"));
    assert!(PhpChange::accepts("mixed", "int"));
    assert!(PhpChange::accepts("Int", "int"));
}

#[test]
fn a_narrower_or_different_type_does_not_accept_the_other() {
    assert!(!PhpChange::accepts("int", "int|string"));
    assert!(!PhpChange::accepts("string", "int"));
    assert!(!PhpChange::accepts("int", "?int"));
    assert!(!PhpChange::accepts("int", ""));
    assert!(!PhpChange::accepts("int|string", "mixed"));
}

#[test]
fn a_parameter_list_that_keeps_its_names_lost_only_trailing_ones() {
    let one = vec![Param::new(0, "one".into(), Some("int".into()))];
    let two = vec![
        Param::new(0, "one".into(), Some("int".into())),
        Param::new(1, "options".into(), Some("array".into())),
    ];
    assert!(PhpChange::kept_in_place(&two, &one));
}

#[test]
fn a_parameter_list_that_renames_a_kept_parameter_is_not_kept_in_place() {
    let old = vec![
        Param::new(0, "a".into(), Some("int".into())),
        Param::new(1, "b".into(), Some("int".into())),
    ];
    let new = vec![Param::new(0, "c".into(), Some("int".into()))];
    assert!(!PhpChange::kept_in_place(&old, &new));
}

#[test]
fn a_missing_property_default_reads_as_null() {
    assert!(PhpChange::same_default("", "null"));
    assert!(PhpChange::same_default("null", ""));
    assert!(PhpChange::same_default("", ""));
    assert!(!PhpChange::same_default("", "1"));
    assert!(!PhpChange::same_default("1", "2"));
}

#[test]
fn a_widened_type_is_not_reported_unless_the_signature_binds_implementers() {
    assert!(!PhpChange::type_reported(false, "int|string", "int"));
    assert!(PhpChange::type_reported(true, "int|string", "int"));
}

#[test]
fn a_missing_mixed_or_unchanged_type_is_never_reported() {
    assert!(!PhpChange::type_reported(true, "", "int"));
    assert!(!PhpChange::type_reported(true, "mixed", "int"));
    assert!(!PhpChange::type_reported(true, "Int", "int"));
}

#[test]
fn a_narrowed_type_is_reported() {
    assert!(PhpChange::type_reported(false, "int", "int|string"));
}
