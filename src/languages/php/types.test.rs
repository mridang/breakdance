use super::*;

/// The reader of the classes `Demo\Lib\Client` and `Demo\Lib\Sub\Box`.
fn types() -> Types {
    Types::new(&["Demo\\Lib\\Client".into(), "Demo\\Lib\\Sub\\Box".into()])
}

/// The origin and target of a type text written in `Demo\Lib`.
fn origin(text: &str) -> (Origin, Option<String>) {
    let t = types().parse(text, Some("Demo\\Lib"), None, &Scope::default());
    (t.origin, t.target)
}

#[test]
fn splits_outside_brackets() {
    assert_eq!(
        Types::split("array<int|string>|null", '|'),
        vec!["array<int|string>", "null"]
    );
}

#[test]
fn keeps_empty_parts_and_trims_the_rest() {
    assert_eq!(Types::split("int||string", '|'), vec!["int", "", "string"]);
    assert_eq!(Types::split(" int , string ", ','), vec!["int", "string"]);
    assert_eq!(Types::split("", '|'), vec![""]);
}

#[test]
fn quotes_are_not_literals() {
    assert_eq!(Types::split("'a|b'|int", '|'), vec!["'a", "b'", "int"]);
}

#[test]
fn the_package_is_the_namespace_every_class_shares() {
    assert_eq!(types().package(), "Demo\\Lib");
    assert_eq!(Types::new(&[]).package(), "");
}

#[test]
fn a_relative_name_resolves_in_its_namespace_in_any_case() {
    assert_eq!(
        origin("client"),
        (Origin::Internal, Some("Demo\\Lib\\Client".into()))
    );
}

#[test]
fn pseudo_types_and_stdlib_classes_are_builtin() {
    assert_eq!(origin("INT").0, Origin::Builtin);
    assert_eq!(origin("\\RuntimeException").0, Origin::Builtin);
}

#[test]
fn unplaced_names_are_unknown_internal_or_external() {
    assert_eq!(origin("Missing").0, Origin::Unknown);
    assert_eq!(origin("\\Missing").0, Origin::Builtin);
    assert_eq!(origin("\\Demo\\Lib\\Gone").0, Origin::Internal);
    assert_eq!(origin("\\Other\\Gone").0, Origin::External);
}

#[test]
fn unions_and_generics_read_their_members() {
    let t = types().parse(
        "?array<int, Client>|null",
        Some("Demo\\Lib"),
        None,
        &Scope::default(),
    );
    assert_eq!(t.nullable, Some(true));
    assert_eq!(t.args.len(), 2);
    assert_eq!(
        t.args[0].args[1].target.as_deref(),
        Some("Demo\\Lib\\Client")
    );
    assert_eq!(t.args[0].args[1].nullable, None);
}

#[test]
fn a_type_parameter_in_scope_is_marked() {
    let scope = Scope::of_names(&["T"]);
    let t = types().parse("T[]", Some("Demo\\Lib"), Some(false), &scope);
    assert_eq!(t.origin, Origin::Builtin);
    assert_eq!(t.args[0].origin, Origin::TypeParam);
    assert_eq!(t.nullable, Some(false));
}
