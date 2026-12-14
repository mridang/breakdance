//! Unit tests for `shape`, kept beside the code they check.

use super::*;

fn shape() -> Shape {
    Shape::new(
        BTreeSet::from(["sealed".to_string()]),
        vec![("extends".to_string(), "Base".to_string())],
        vec![
            TypeParam::new("K".into(), Vec::new()),
            TypeParam::new("V".into(), Vec::new()),
        ],
        BTreeMap::from([("ext.setter".to_string(), "\"public\"".to_string())]),
    )
}

#[test]
fn an_empty_shape_has_nothing() {
    let empty = Shape::default();
    assert!(!empty.has_modifier("sealed"));
    assert!(empty.supertypes().is_empty());
    assert!(empty.type_params().is_empty());
    assert_eq!(empty.attribute("ext.setter"), None);
}

#[test]
fn a_shape_answers_for_its_modifiers_supertypes_type_params_and_attributes() {
    let shape = shape();
    assert!(shape.has_modifier("sealed"));
    assert_eq!(shape.supertypes().len(), 1);
    assert_eq!(
        shape
            .type_params()
            .iter()
            .map(TypeParam::name)
            .collect::<Vec<_>>(),
        ["K", "V"]
    );
    assert_eq!(shape.attribute("ext.setter"), Some("\"public\""));
}

#[test]
fn supertype_names_are_empty_until_given() {
    assert!(shape().supertype_names().is_empty());
    let named = shape().with_supertype_names(BTreeSet::from(["pkg.Base".to_string()]));
    assert_eq!(
        named.supertype_names().iter().collect::<Vec<_>>(),
        ["pkg.Base"]
    );
    assert_eq!(named.supertypes().len(), 1);
}

#[test]
fn related_keeps_one_relation_word_in_position_order() {
    let shape = Shape::new(
        BTreeSet::from(["unsafe".to_string(), "const".to_string()]),
        vec![
            ("extends".to_string(), "Send".to_string()),
            ("implements".to_string(), "Copy".to_string()),
            ("extends".to_string(), "Clone".to_string()),
        ],
        Vec::new(),
        BTreeMap::new(),
    );
    assert_eq!(shape.related("extends"), ["Send", "Clone"]);
    assert_eq!(shape.related("implements"), ["Copy"]);
    assert_eq!(shape.supertypes().len(), 3);
    let words: Vec<&str> = shape.modifiers().iter().map(String::as_str).collect();
    assert_eq!(words, ["const", "unsafe"]);
}

#[test]
fn supertypes_in_order_keep_position_and_repeats_until_given() {
    assert!(shape().supertypes_in_order().is_empty());
    let ordered = shape().with_supertypes_in_order(vec![
        "pkg.Zed".to_string(),
        "pkg.Base".to_string(),
        "pkg.Zed".to_string(),
    ]);
    assert_eq!(
        ordered.supertypes_in_order(),
        ["pkg.Zed", "pkg.Base", "pkg.Zed"]
    );
    assert!(ordered.supertype_names().is_empty());
}
