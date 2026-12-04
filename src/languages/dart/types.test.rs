//! Unit tests for `types`, kept beside the code they check.

use super::*;

/// A reader of the `demo` package that declares `Api`, and links `Client` to the `http` package
/// and `Thing` to two libraries.
fn types() -> Types {
    let libraries = BTreeMap::from([
        ("Client".to_string(), vec!["package:http/http.dart".into()]),
        ("Future".to_string(), vec!["dart:async".into()]),
        (
            "Thing".to_string(),
            vec!["package:a/a.dart".into(), "package:b/b.dart".into()],
        ),
    ]);
    Types::new(
        "demo",
        ["package:demo/demo.dart#Api".to_string()],
        libraries,
    )
}

#[test]
fn a_declared_name_is_internal() {
    let ty = types().parse("Api");
    assert_eq!(ty.origin, Origin::Internal);
    assert_eq!(ty.target.as_deref(), Some("package:demo/demo.dart#Api"));
}

#[test]
fn a_name_linked_to_another_package_is_external() {
    let ty = types().parse("Client?");
    assert_eq!((ty.origin, ty.nullable), (Origin::External, Some(true)));
    assert_eq!(ty.target.as_deref(), Some("package:http/http.dart#Client"));
}

#[test]
fn a_name_linked_to_two_libraries_falls_back_to_the_builtins() {
    assert_eq!(types().parse("Thing").origin, Origin::Unknown);
    assert_eq!(types().parse("int").origin, Origin::Builtin);
}

#[test]
fn generic_arguments_are_read_in_turn() {
    let ty = types().parse("Future<Map<String, Api>>");
    assert_eq!(ty.origin, Origin::Builtin);
    let inner = &ty.args[0];
    let args = inner.args.iter().map(|a| a.origin.clone());
    assert_eq!(
        args.collect::<Vec<_>>(),
        vec![Origin::Builtin, Origin::Internal]
    );
}

#[test]
fn special_types_have_a_fixed_nullability() {
    let nullable = |text| types().parse(text).nullable;
    assert_eq!(
        (nullable("dynamic"), nullable("void"), nullable("int")),
        (Some(true), None, Some(false))
    );
}

#[test]
fn a_function_type_has_no_origin_nor_arguments() {
    let ty = types().parse("void Function(Api)");
    assert_eq!((ty.origin, ty.args.len()), (Origin::Unknown, 0));
}

#[test]
fn a_trailing_empty_argument_is_dropped() {
    assert_eq!(
        Types::split("int, ,"),
        vec!["int".to_string(), String::new()]
    );
}
