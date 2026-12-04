use super::*;
use crate::model::Origin;

#[test]
fn split_top_keeps_empty_parts_and_ignores_commas_in_arguments() {
    assert_eq!(
        SYNTAX.split_top("A<B,C>, , D", ','),
        vec!["A<B,C>", "", "D"]
    );
    assert_eq!(SYNTAX.split_top("A,", ','), vec!["A", ""]);
}

#[test]
fn erase_drops_type_arguments_and_whitespace() {
    assert_eq!(Model::erase("Map<K, V>[]"), "Map[]");
    assert_eq!(Model::erase("int"), "int");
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
    assert_eq!(Model::common_package(&types), "demo");
}

#[test]
fn a_type_variable_in_scope_is_its_own_origin_and_a_bare_unknown_name_stays_unknown() {
    let model = Model::new(&[]);
    let scope = Model::bare(["T".to_string()]);
    assert_eq!(model.type_ref("T", &scope, false).origin, Origin::TypeParam);
    assert_eq!(
        model.type_ref("List<T>", &scope, false).args[0].origin,
        Origin::TypeParam
    );
    assert_eq!(
        model.type_ref("Widget", &scope, false).origin,
        Origin::Unknown
    );
}

#[test]
fn an_array_takes_the_origin_of_its_element() {
    let model = Model::new(&[]);
    let scope = Model::bare([]);
    assert_eq!(
        model.type_ref("java.lang.String[]", &scope, false).origin,
        Origin::Builtin
    );
    assert_eq!(model.type_ref("int[]", &scope, false).nullable, None);
    assert_eq!(model.type_ref("int", &scope, false).nullable, Some(false));
}
