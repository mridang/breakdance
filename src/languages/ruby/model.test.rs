//! Unit tests for `model`, kept beside the code they check.

use super::*;

#[test]
fn an_access_word_round_trips() {
    for a in [Access::Public, Access::Protected, Access::Private] {
        assert_eq!(Access::parse(a.word()), Some(a));
    }
}

#[test]
fn an_unknown_access_word_is_none() {
    assert_eq!(Access::parse("module_function"), None);
}

#[test]
fn a_scope_defaults_to_the_instance() {
    assert_eq!(Scope::default().word(), "instance");
    assert_eq!(Scope::Class.word(), "class");
}
