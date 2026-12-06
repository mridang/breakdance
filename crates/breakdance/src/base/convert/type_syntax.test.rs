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

#[test]
/// Trim mode keeps the inner whitespace of a type text and trims only its ends.
fn trim_whitespace_keeps_inner_whitespace() {
    let go = JAVA.with_whitespace(Whitespace::Trim);
    let t = go.parse(
        "  java.util.Map< String,  int>  ",
        &Scope::default(),
        &names(),
    );
    assert_eq!(t.text, "java.util.Map< String,  int>");
}

#[test]
/// Collapse mode, the default, turns every run of whitespace into one space.
fn collapse_whitespace_is_the_default() {
    let t = JAVA.parse("java.util.Map< String,  int>", &Scope::default(), &names());
    assert_eq!(t.text, "java.util.Map< String, int>");
}

#[test]
/// An array prefix makes a type an array of its element, as Go writes `[]T`.
fn array_prefix_makes_an_array_of_its_element() {
    let go = TypeSyntax::new(".")
        .with_array_prefix("[]")
        .with_builtins(&["int"]);
    let t = go.parse("[]int", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.args[0].text, "int");
}

#[test]
/// Without an array prefix, a leading `[]` is part of an unresolved name with no arguments.
fn without_array_prefix_the_brackets_are_part_of_the_name() {
    let t = TypeSyntax::new(".").parse("[]int", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Unknown);
    assert!(t.args.is_empty());
}

#[test]
/// An element array origin makes an array take the origin and target of its element.
fn element_array_origin_takes_the_element_origin() {
    let java = JAVA.with_array_origin(ArrayOrigin::Element);
    let t = java.parse("com.acme.Foo[]", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target.as_deref(), Some("com.acme.Foo"));
    assert!(t.args.is_empty());
}

#[test]
/// A pointer marker makes a type a builtin pointer to its element.
fn pointer_marker_makes_a_builtin_of_its_element() {
    let dotnet = TypeSyntax::new(".").with_pointer('*');
    let t = dotnet.parse("com.acme.Foo*", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.args[0].target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// Without a pointer marker, a trailing `*` is part of an unresolved name with no arguments.
fn without_pointer_marker_the_star_is_part_of_the_name() {
    let t = TypeSyntax::new(".").parse("org.other.Foo*", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::External);
    assert!(t.args.is_empty());
}

#[test]
/// A rank array such as `Foo[,]` makes a builtin array of its element.
fn rank_arrays_make_a_builtin_of_the_element() {
    let dotnet = TypeSyntax::new(".").with_rank_arrays();
    let t = dotnet.parse("com.acme.Foo[,]", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.args[0].target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// Without rank arrays, `[,]` is part of an unresolved name with no arguments.
fn without_rank_arrays_the_brackets_are_part_of_the_name() {
    let t = TypeSyntax::new(".").parse("org.other.Foo[,]", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::External);
    assert!(t.args.is_empty());
}

#[test]
/// A wildcard takes the origin of its bound, and the bound is its single argument.
fn wildcard_takes_the_origin_of_its_bound() {
    let java = JAVA.with_wildcards(&["? extends ", "? super "]);
    let t = java.parse("? extends com.acme.Foo", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.args[0].target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// Without wildcard prefixes, a `? extends` text is part of an unresolved name with no arguments.
fn without_wildcards_the_bound_text_is_part_of_the_name() {
    let t = JAVA.parse("? extends org.other.Foo", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::External);
    assert!(t.args.is_empty());
}

#[test]
/// A bare `?` stays as it is, even with wildcard prefixes set.
fn bare_question_mark_stays_a_plain_name() {
    let java = JAVA.with_wildcards(&["? extends ", "? super "]);
    let t = java.parse("?", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Unknown);
    assert!(t.args.is_empty());
}

#[test]
/// With builtins first, a stdlib name the snapshot declares is a builtin with no target.
fn builtins_first_beats_a_declared_stdlib_name() {
    let names = Names::new("com.acme").with_declared(["java.util.Date".to_string()]);
    let t = JAVA
        .with_builtins_first()
        .parse("java.util.Date", &Scope::default(), &names);
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.target, None);
}

#[test]
/// By default a declared stdlib name is internal and targets its id.
fn declared_stdlib_name_is_internal_by_default() {
    let names = Names::new("com.acme").with_declared(["java.util.Date".to_string()]);
    let t = JAVA.parse("java.util.Date", &Scope::default(), &names);
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target.as_deref(), Some("java.util.Date"));
}

#[test]
/// Case-insensitive matching finds a builtin whatever the case of the written name.
fn case_insensitive_matches_a_builtin_in_any_case() {
    let php = TypeSyntax::new("\\")
        .with_builtins(&["string"])
        .with_case_insensitive();
    let t = php.parse("STRING", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
}

#[test]
/// By default builtin names are matched in their exact case.
fn builtins_are_case_sensitive_by_default() {
    let php = TypeSyntax::new("\\").with_builtins(&["string"]);
    let t = php.parse("STRING", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Unknown);
}

#[test]
/// An origin hook that answers wins over the built-in rules.
fn origin_hook_answer_wins_over_the_builtin_rules() {
    let java = JAVA.with_origin(|base, _, _| (base == "int").then_some((Origin::External, None)));
    let t = java.parse("int", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::External);
}

#[test]
/// An origin hook that answers `None` lets the built-in rules decide.
fn origin_hook_none_falls_through_to_the_builtin_rules() {
    let java = JAVA.with_origin(|_, _, _| None);
    let t = java.parse("int", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Builtin);
}

#[test]
/// A nullable hook decides nullability from the text, here a `| None` suffix.
fn nullable_hook_reads_the_text() {
    let python =
        TypeSyntax::new(".").with_nullable(|text| text.ends_with("| None").then_some(true));
    let t = python.parse("com.acme.Foo | None", &Scope::default(), &names());
    assert_eq!(t.nullable, Some(true));
}

#[test]
/// Without a nullable hook, a text with no marker has unknown nullability.
fn unmarked_text_has_unknown_nullability_by_default() {
    let t = JAVA.parse("com.acme.Foo | None", &Scope::default(), &names());
    assert_eq!(t.nullable, None);
}

#[test]
/// With unmarked nullability, a type with no marker is not nullable.
fn unmarked_type_is_not_nullable() {
    let dart = TypeSyntax::new(".").with_unmarked_nullable();
    let t = dart.parse("int", &Scope::default(), &names());
    assert_eq!(t.nullable, Some(false));
}

#[test]
/// A marked type stays nullable when unmarked types are not.
fn marked_type_stays_nullable_with_unmarked_nullability() {
    let dart = TypeSyntax::new(".")
        .with_nullable_suffix('?')
        .with_unmarked_nullable();
    let t = dart.parse("int?", &Scope::default(), &names());
    assert_eq!(t.nullable, Some(true));
}

#[test]
/// An argument hook parses each generic argument, here to a fixed text.
fn argument_hook_parses_each_argument() {
    let php = TypeSyntax::new("\\").with_argument(|_, _, _, _| TypeRef::text("hooked"));
    let t = php.parse("Foo<int, string>", &Scope::default(), &names());
    assert_eq!(t.args.len(), 2);
    assert_eq!(t.args[0].text, "hooked");
}

#[test]
/// With the arity suffix on, a trailing `` `N `` is dropped before the name is looked up.
fn arity_suffix_is_stripped_before_lookup() {
    let dotnet = TypeSyntax::new(".").with_arity_suffix();
    let t = dotnet.parse("com.acme.Foo`1", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// By default the arity suffix is part of the name, so the name is not found.
fn arity_suffix_is_kept_by_default() {
    let t = TypeSyntax::new(".").parse("org.other.Foo`1", &Scope::default(), &names());
    assert_eq!(t.origin, Origin::External);
    assert_eq!(t.target, None);
}

#[test]
/// With text arguments, generic arguments are not filled, and the base name is still resolved.
fn text_arguments_leave_the_arguments_empty() {
    let ts = JAVA.with_text_arguments();
    let t = ts.parse(
        "java.util.Map<String, com.acme.Foo>",
        &Scope::default(),
        &names(),
    );
    assert_eq!(t.origin, Origin::Builtin);
    assert!(t.args.is_empty());
}

#[test]
/// With bare names on, a bare type name is internal and targets the declared id that ends in it.
fn bare_names_make_a_bare_type_internal() {
    let names = Names::new("")
        .with_declared(["lib.Foo".to_string()])
        .with_bare_names();
    let t = TypeSyntax::new(".").parse("Foo", &Scope::default(), &names);
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target.as_deref(), Some("lib.Foo"));
}

#[test]
/// With the arity lookup on, a generic name is looked up with its argument count appended.
fn arity_lookup_finds_the_generic_id() {
    let names = Names::new("lib").with_declared(["lib.Box`1".to_string()]);
    let dotnet = TypeSyntax::new(".").with_arity_lookup();
    let t = dotnet.parse("lib.Box<int>", &Scope::default(), &names);
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target.as_deref(), Some("lib.Box`1"));
    assert_eq!(t.text, "lib.Box<int>");
}

#[test]
/// By default a generic name is looked up without its arity, so the generic id is not found.
fn generic_name_is_looked_up_without_arity_by_default() {
    let names = Names::new("lib").with_declared(["lib.Box`1".to_string()]);
    let t = TypeSyntax::new(".").parse("lib.Box<int>", &Scope::default(), &names);
    assert_eq!(t.origin, Origin::Internal);
    assert_eq!(t.target, None);
}

#[test]
/// A name with no generic arguments is looked up as written even with the arity lookup on.
fn arity_lookup_leaves_a_plain_name_alone() {
    let dotnet = TypeSyntax::new(".").with_arity_lookup();
    let t = dotnet.parse("com.acme.Foo", &Scope::default(), &names());
    assert_eq!(t.target.as_deref(), Some("com.acme.Foo"));
}

#[test]
/// With the package first, a name of a package under a standard-library root is internal.
fn own_first_beats_a_stdlib_root() {
    let names = Names::new("java.acme");
    let t = JAVA
        .with_own_first()
        .parse("java.acme.Bar", &Scope::default(), &names);
    assert_eq!(t.origin, Origin::Internal);
}

#[test]
/// By default a standard-library root wins over the analysed package.
fn stdlib_root_beats_the_package_by_default() {
    let names = Names::new("java.acme");
    let t = JAVA.parse("java.acme.Bar", &Scope::default(), &names);
    assert_eq!(t.origin, Origin::Builtin);
}

#[test]
/// With `->` named as an arrow, a function type in a generic argument stays one argument.
fn an_arrow_keeps_a_function_type_argument_whole() {
    let swift = TypeSyntax::new(".").with_arrows(&["->"]);
    let t = swift.parse("Result<(Int) -> Void, Error>", &Scope::default(), &names());
    let args: Vec<&str> = t.args.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(args, ["(Int) -> Void", "Error"]);
}

#[test]
/// By default the `>` of an arrow closes a generic bracket, as it always has.
fn without_arrows_the_arrow_head_closes_a_bracket() {
    assert_eq!(
        TypeSyntax::new(".").split_top("(Int) -> Void, Error", ','),
        ["(Int) -> Void, Error"]
    );
}
