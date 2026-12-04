//! Unit tests for `convert`, kept beside the private code they check.

use super::*;

#[test]
/// The first item for each key is the one kept, in order.
fn first_of_keeps_the_first_item_for_each_key() {
    let kept = first_of(vec![("a", 1), ("b", 2), ("a", 3)], |(k, _)| *k);
    assert_eq!(kept, [("a", 1), ("b", 2)]);
}

#[test]
/// Supertypes come out sorted by relation and text, with the first copy of each pair.
fn supertypes_sort_and_keep_the_first_of_each_pair() {
    let sup = |relation: &str, text: &str, target: Option<&str>| Supertype {
        relation: relation.into(),
        ty: TypeRef {
            target: target.map(String::from),
            ..TypeRef::text(text)
        },
    };
    let kept = dedup_supertypes(vec![
        sup("extends", "B", None),
        sup("conforms", "Z", None),
        sup("conforms", "Z", Some("Lib.Z")),
        sup("conforms", "A", None),
    ]);
    let got: Vec<(&str, &str, Option<&str>)> = kept
        .iter()
        .map(|s| {
            (
                s.relation.as_str(),
                s.ty.text.as_str(),
                s.ty.target.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("conforms", "A", None),
            ("conforms", "Z", None),
            ("extends", "B", None),
        ]
    );
}

#[test]
/// A symbol whose parameter types do not tell it from a sibling takes a number.
fn colliding_ids_take_a_number_when_the_disambiguator_is_taken() {
    let (a, b) = ("usr-a".to_string(), "usr-b".to_string());
    let keyed = vec![("X".to_string(), &a), ("X".to_string(), &b)];
    let ids = number(&keyed, "Lib.f", 0, BTreeSet::new());
    assert_eq!(
        ids,
        [
            ("usr-a".to_string(), "Lib.f~X".to_string()),
            ("usr-b".to_string(), "Lib.f~1".to_string()),
        ]
    );
}

#[test]
/// An empty disambiguator falls back to the position.
fn an_empty_disambiguator_takes_the_position() {
    let (a, b) = ("usr-a".to_string(), "usr-b".to_string());
    let keyed = vec![(String::new(), &a), ("X".to_string(), &b)];
    let ids = number(&keyed, "Lib.f", 0, BTreeSet::new());
    assert_eq!(
        ids,
        [
            ("usr-a".to_string(), "Lib.f~0".to_string()),
            ("usr-b".to_string(), "Lib.f~X".to_string()),
        ]
    );
}
