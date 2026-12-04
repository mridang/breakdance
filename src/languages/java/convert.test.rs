use super::*;

#[test]
fn split_top_keeps_empty_parts_and_ignores_commas_in_arguments() {
    assert_eq!(split_top("A<B,C>, , D"), vec!["A<B,C>", "", "D"]);
    assert_eq!(split_top("A,"), vec!["A", ""]);
}

#[test]
fn erase_drops_type_arguments_and_whitespace() {
    assert_eq!(erase("Map<K, V>[]"), "Map[]");
    assert_eq!(erase("int"), "int");
}

#[test]
fn the_package_is_the_longest_prefix_the_top_level_types_share() {
    let decl = |name: &str| Type {
        qualified_name: name.into(),
        ..Type::default()
    };
    let types = [
        decl("demo.util.Box"),
        decl("demo.util.Pair"),
        decl("demo.Box"),
    ];
    assert_eq!(common_package(&types), "demo");
}

#[test]
fn equal_keys_keep_their_input_order() {
    let ordered = ordered_by([("b", 1), ("a", 2), ("b", 3)]);
    assert_eq!(ordered, vec![2, 1, 3]);
}

#[test]
fn a_type_variable_in_scope_is_its_own_origin_and_a_bare_unknown_name_stays_unknown() {
    let names = Names {
        types: BTreeSet::new(),
        package: "demo".into(),
        decl: BTreeMap::new(),
    };
    let scope = Scope {
        names: &names,
        vars: vec!["T".into()],
    };
    assert_eq!(parse_type("T", &scope, false).origin, Origin::TypeParam);
    assert_eq!(
        parse_type("List<T>", &scope, false).args[0].origin,
        Origin::TypeParam
    );
    assert_eq!(parse_type("Widget", &scope, false).origin, Origin::Unknown);
}
