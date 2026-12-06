//! Unit tests for `types`, kept beside the code they check.

use super::*;

/// The type reader of the namespaces `A`, `A::B` and `A::B::C`.
fn types() -> Types {
    Types::new(["A", "A::B", "A::B::C"].map(String::from))
}

/// YARD notation is spelled as RBS, and several types make a union.
#[test]
fn yard_notation_is_spelled_as_rbs() {
    let types = ["Hash{Symbol => Array<Boolean>}", "nil"].map(String::from);
    assert_eq!(Types::rbs(&types), "Hash[Symbol , Array[bool]] | nil");
}

/// The package root is the first segment every id shares.
#[test]
fn the_package_is_the_shared_root() {
    assert_eq!(types().package(), "A");
    assert_eq!(Types::new(["A", "B"].map(String::from)).package(), "");
}

/// A name resolves from the owner outwards, and a leading `::` makes it absolute.
#[test]
fn a_name_resolves_from_its_owner_outwards() {
    let t = types();
    assert_eq!(t.parse("C", "A::B").target.as_deref(), Some("A::B::C"));
    assert_eq!(t.parse("B", "A::B::C").target.as_deref(), Some("A::B"));
    assert_eq!(t.parse("::A::Z", "A::B").origin, Origin::Internal);
    assert_eq!(t.parse("::C", "A::B").origin, Origin::External);
    assert_eq!(t.parse("::Other", "A").origin, Origin::External);
    assert_eq!(t.parse("Other", "A").origin, Origin::Internal);
}

/// Literals and core names are builtin; without a package root an unknown name is unknown.
#[test]
fn literals_and_core_names_are_builtin() {
    let t = types();
    for text in [":sym", "\"s\"", "1", "-1", "String", "_Each"] {
        assert_eq!(t.parse(text, "A").origin, Origin::Builtin, "{text}");
    }
    let rootless = Types::new(["A", "B"].map(String::from));
    assert_eq!(rootless.parse("Other", "A").origin, Origin::Unknown);
}

/// `nil` and `?` are nullable, a constant is not, and a union is nullable when a member is.
#[test]
fn nullability_follows_nil_the_marker_and_constants() {
    let t = types();
    assert_eq!(t.parse("nil", "A").nullable, Some(true));
    assert_eq!(t.parse("String?", "A").nullable, Some(true));
    assert_eq!(t.parse("String", "A").nullable, Some(false));
    assert_eq!(t.parse("self", "A").nullable, None);
    let union = t.parse("String | nil", "A");
    assert_eq!(union.nullable, Some(true));
    assert_eq!(union.origin, Origin::Builtin);
    assert_eq!(t.parse("String | B", "A").origin, Origin::Internal);
}

/// A generic reads its arguments, and a group is unwrapped but keeps its text.
#[test]
fn generics_read_their_arguments_and_groups_unwrap() {
    let t = types();
    let list = t.parse("Array[B]", "A");
    assert_eq!(list.args[0].target.as_deref(), Some("A::B"));
    let group = t.parse("(B)?", "A");
    assert_eq!(group.text, "(B)?");
    assert_eq!(group.target.as_deref(), Some("A::B"));
    assert_eq!(group.nullable, Some(true));
}
