//! structure.xml: class declarations, flags, docs and duplicates.

use super::*;

#[test]
fn same_short_name_in_two_namespaces_keeps_two_ids() {
    let s = snap();
    let classes: Vec<(&str, &str)> = s
        .symbols
        .iter()
        .filter(|x| x.kind == Kind::Class)
        .map(|x| (x.id.as_str(), x.name.as_str()))
        .collect();
    assert_eq!(classes, [("N1\\C", "C"), ("N4\\C", "C")]);
}

#[test]
fn class_flags_docs_and_supertypes() {
    let s = snap();
    let c = sym(&s, "N1\\C");
    assert_eq!(c.modifiers, ["final"]);
    assert_eq!(c.docs.as_deref(), Some("First & only <one>."));
    let rels: Vec<(&str, &str)> = c
        .supertypes
        .iter()
        .map(|x| (x.relation.as_str(), x.ty.text.as_str()))
        .collect();
    assert_eq!(
        rels,
        [("extends", "\\N1\\Base"), ("implements", "\\N1\\Iface")]
    );
    assert_eq!(c.location.as_ref().and_then(|l| l.line), Some(3));
    assert_eq!(
        c.location.as_ref().map(|l| l.file.as_str()),
        Some("One.php")
    );
}

#[test]
fn internal_class_is_marked() {
    let s = snap();
    assert!(sym(&s, "N4\\C").internal);
}
