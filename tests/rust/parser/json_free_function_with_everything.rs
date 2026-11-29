//! json parser tests: free_function_with_everything, trait_with_supertrait_and_members.

use crate::common::*;
use serde_json::json;
use super_ast::model::Kind;

#[test]
fn free_function_with_everything() {
    let s = snap();
    let g = get(&s, "sample_api::generic");
    let names: Vec<&str> = g.type_params.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["'a", "T", "N"]);
    assert_eq!(g.type_params[1].bounds[0].text, "'a");
    assert_eq!(g.ext["const_params"], json!({"N": "usize"}));
    let sig = g.signature.as_ref().unwrap();
    assert_eq!(sig.params[0].name, "a");
    assert_eq!(sig.params[0].ty.as_ref().unwrap().text, "&'a [T; N]");
    assert_eq!(
        sig.params[1].ty.as_ref().unwrap().text,
        "impl Fn(&T) -> bool"
    );
    assert_eq!(
        sig.returns.as_ref().unwrap().text,
        "Box<dyn Iterator<Item = &'a T> + 'a>"
    );
}

#[test]
fn trait_with_supertrait_and_members() {
    let s = snap();
    let t = get(&s, "sample_api::Shape");
    assert_eq!(t.kind, Kind::Trait);
    assert_eq!(t.supertypes.len(), 1);
    assert_eq!(t.supertypes[0].relation, "extends");
    assert_eq!(t.supertypes[0].ty.text, "Debug");
    assert_eq!(t.ext["dyn_compatible"], json!(false));
    let area = get(&s, "sample_api::Shape::area");
    assert!(area.modifiers.is_empty());
    let name = get(&s, "sample_api::Shape::name");
    assert_eq!(name.modifiers, ["default"]);
    let n = get(&s, "sample_api::Shape::N");
    assert_eq!(n.value.as_deref(), Some("3"));
    assert_eq!(n.ty.as_ref().unwrap().text, "usize");
    let out = get(&s, "sample_api::Shape::Out");
    assert_eq!(out.kind, Kind::TypeAlias);
    assert!(out.ty.is_none());
    let tuple = get(&s, "sample_api::shapes::Tuple");
    assert!(
        tuple
            .supertypes
            .iter()
            .any(|x| x.ty.text == "Shape" && x.relation == "implements")
    );
    let imp = tuple.ext["trait_impls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["trait"] == "Shape")
        .unwrap();
    assert_eq!(imp["assoc"], json!({"Out": "()"}));
    assert_eq!(imp["methods"], json!(["area"]));
    assert_eq!(tuple.ext["stripped_positions"], json!([1]));
}
