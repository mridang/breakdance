//! Unit tests for `type_supertype_removed`, kept beside the code they check.

use super::*;

#[test]
fn an_actor_implies_the_conformances_the_standard_library_gives_it() {
    assert!(implies("_Concurrency.Actor", "Swift.Sendable"));
    assert!(implies("_Concurrency.Actor", "Swift.SendableMetatype"));
    assert!(implies("_Concurrency.Actor", "_Concurrency.AnyActor"));
    assert!(implies("Swift.Sendable", "Swift.SendableMetatype"));
    assert!(implies("Swift.Error", "Swift.Sendable"));
}

#[test]
fn a_conformance_does_not_imply_itself_or_its_parent() {
    assert!(!implies("Swift.Sendable", "Swift.Sendable"));
    assert!(!implies("Swift.Sendable", "_Concurrency.Actor"));
    assert!(!implies("Swift.SendableMetatype", "Swift.Sendable"));
    assert!(!implies("Swift.Equatable", "Swift.Hashable"));
}

#[test]
fn another_lost_conformance_implies_the_inferred_ones_but_they_do_not_imply_each_other() {
    assert!(implies("Swift.CustomStringConvertible", "Swift.Copyable"));
    assert!(implies("Swift.CustomStringConvertible", "Swift.Escapable"));
    assert!(!implies("Swift.Copyable", "Swift.Escapable"));
    assert!(!implies("Swift.Escapable", "Swift.Copyable"));
}
