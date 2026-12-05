use super::*;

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

