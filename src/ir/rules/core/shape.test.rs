//! Unit tests for `shape`, kept beside the code they check.

use super::*;

fn shape() -> Shape {
    Shape::new(
        BTreeSet::from(["sealed".to_string()]),
        BTreeSet::from([("extends".to_string(), "Base".to_string())]),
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
    assert!(empty.type_param_names().is_empty());
    assert_eq!(empty.attribute("ext.setter"), None);
}

#[test]
fn a_shape_answers_for_its_modifiers_supertypes_type_params_and_attributes() {
    let shape = shape();
    assert!(shape.has_modifier("sealed"));
    assert_eq!(shape.supertypes().len(), 1);
    assert_eq!(shape.type_param_names(), ["K", "V"]);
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
