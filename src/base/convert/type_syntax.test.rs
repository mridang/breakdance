//! Unit tests for `type_syntax`, kept beside the code they check.

use super::*;
use crate::model::{Origin, TypeParam};

/// A Java-like syntax: dot separator, array suffix, `java` as the standard library.
const JAVA: TypeSyntax = TypeSyntax::new(".")
    .with_array("[]")
    .with_builtins(&["int", "String"])
    .with_stdlib(&["java"]);

/// Names of a package `com.acme` that declares `com.acme.Foo`.
fn names() -> Names {
    Names::new("com.acme").with_declared(["com.acme.Foo".to_string()])
}

/// A scope with one type parameter `T`.
fn scope_t() -> Scope {
    Scope::of(&[TypeParam {
        name: "T".into(),
        bounds: vec![],
        variance: None,
        default: None,
    }])
}

#[test]
/// A listed builtin name is a builtin with no target and no nullability.
fn listed_builtin_is_builtin() {
    let t = JAVA.parse("int", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.target, None);
    assert_eq!(t.nullable, None);
}

#[test]
/// A name the snapshot declares is internal and targets its id.
fn declared_name_targets_its_id() {
    let t = JAVA.parse("com.acme.Foo", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// A name under the analysed package that the snapshot does not list is internal with no target.
fn own_package_name_not_declared_is_internal_without_target() {
    let t = JAVA.parse("com.acme.Bar", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target, None);
}

#[test]
/// A qualified name from another package is external.
fn dependency_name_is_external() {
    let t = JAVA.parse("org.other.Baz", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::External);
}

#[test]
/// A bare name that nothing places is unknown.
fn bare_unknown_name_is_unknown() {
    let t = JAVA.parse("Bar", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Unknown);
}

#[test]
/// A name under a standard-library root is a builtin.
fn stdlib_root_is_builtin() {
    let t = JAVA.parse("java.util.List", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
}

#[test]
/// A type parameter in scope is marked as one and has no target.
fn type_parameter_in_scope_has_no_target() {
    let t = JAVA.parse("T", &scope_t(), &names());
    assert_eq!(t.origin, Origin::TypeParam);
    assert_eq!(t.target, None);
}

#[test]
/// Generic arguments are read in turn, each with its own origin and target.
fn generic_arguments_are_read_in_turn() {
    let t = JAVA.parse(
        "java.util.Map<String, com.acme.Foo>",
        &Scope::default(),
        &names(),
    );
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.args.len(), 2);
    assert_eq!(t.args[0].origin, Origin::Builtin);
    assert_eq!(t.args[1].target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// A nested generic argument keeps its own arguments.
fn nested_generic_argument_keeps_its_arguments() {
    let t = JAVA.parse(
        "java.util.List<java.util.List<int>>",
        &Scope::default(),
        &names(),
    );
    assert_eq!(t.args[0].args.len(), 1);
    assert_eq!(t.args[0].args[0].text, "int");
}

#[test]
/// An array is a builtin container whose single argument is the element.
fn array_is_builtin_container_of_its_element() {
    let t = JAVA.parse("com.acme.Foo[]", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.args.len(), 1);
    assert_eq!(t.args[0].target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// A nullable suffix is read as nullable and kept in the text.
fn nullable_suffix_is_read_and_kept_in_text() {
    let dart = TypeSyntax::new(".").with_nullable_suffix('?');
    let t = dart.parse("com.acme.Foo?", &Scope::default(), &names());
    assert_eq!(t.text, "com.acme.Foo?");
    assert_eq!(t.nullable, Some(true));
    assert_eq!(t.target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// A nullable prefix is read as nullable and does not change the name it precedes.
fn nullable_prefix_is_read() {
    let php = TypeSyntax::new("\\").with_nullable_prefix('?');
    let t = php.parse("?Foo", &Scope::default(), &names());
    assert_eq!(t.nullable, Some(true));
    assert_eq!(t.origin, Origin::Unknown);
}

#[test]
/// Whitespace in the type text is collapsed, and the text is kept as the collapsed form.
fn whitespace_is_collapsed() {
    let t = JAVA.parse(
        "java.util.Map<  String,\n int>",
        &Scope::default(),
        &names(),
    );
    assert_eq!(t.text, "java.util.Map< String, int>");
}

#[test]
/// Generic arguments are read only from the outer generic list, not from one already closed.
fn generic_text_is_split_at_the_outer_list_only() {
    let t = JAVA.parse("com.acme.Foo<int, String>", &Scope::default(), &names());
    assert_eq!(t.args.len(), 2);
    assert_eq!(t.target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// A custom bracket pair reads its generic arguments.
fn custom_generic_brackets_are_read() {
    let python = TypeSyntax::new(".")
        .with_generics('[', ']')
        .with_builtins(&["list", "int"]);
    let t = python.parse("list[int]", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.args.len(), 1);
    assert_eq!(t.args[0].origin, Origin::Builtin);
}

#[test]
/// A name with a qualified separator other than dot is placed under the package with that
/// separator.
fn own_package_uses_the_given_separator() {
    let php = TypeSyntax::new("\\");
    let names = Names::new("Acme");
    let t = php.parse("Acme\\Other", &Scope::default(), &names);
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target, None);
}

#[test]
/// A separator splits the text into parts that keep brackets whole and keep empty parts.
fn split_top_keeps_empty_parts_and_respects_brackets() {
    assert_eq!(
        JAVA.split_top("a<b, c>|d||e", '|'),
        vec!["a<b, c>", "d", "", "e"]
    );
}

#[test]
/// A split on commas leaves a comma inside nested brackets alone.
fn split_top_ignores_commas_inside_brackets() {
    assert_eq!(JAVA.split_top("a<b, c>, d", ','), vec!["a<b, c>", "d"]);
}
