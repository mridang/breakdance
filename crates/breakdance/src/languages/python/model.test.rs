//! Unit tests for `model`: the place an object is defined in, and how members inherit it.

use super::*;
use crate::base::html::Entry;

/// An entry of `kind` at `path`, holding `members`.
fn entry(kind: &'static str, path: &str, members: Vec<Entry<PySig>>) -> Entry<PySig> {
    Entry {
        members,
        ..Entry::new(kind, path.to_string(), vec![], PySig::default())
    }
}

#[test]
fn a_module_holding_modules_or_at_the_top_is_a_package() {
    assert_eq!(
        Place::module("pkg", false),
        Place::Derived("pkg/__init__.py".into())
    );
    assert_eq!(
        Place::module("pkg.sub", true),
        Place::Derived("pkg/sub/__init__.py".into())
    );
    assert_eq!(
        Place::module("pkg.sub", false),
        Place::Derived("pkg/sub.py".into())
    );
}

#[test]
fn a_member_takes_its_containers_file_without_the_line() {
    let exact = Place::Exact(Location {
        linked: false,
        file: "src/pkg/mod.py".into(),
        line: Some(12),
    });
    assert_eq!(exact.inner(), Some(Place::File("src/pkg/mod.py".into())));
    assert_eq!(exact.location().line, Some(12));
    let derived = Place::Derived("pkg/mod.py".into());
    assert_eq!(derived.inner(), Some(derived.clone()));
    assert_eq!(derived.location().line, None);
    assert!(derived.derived());
    assert!(!Place::File("a.py".into()).derived());
}

#[test]
fn objects_take_the_named_place_else_the_derived_or_inherited_one() {
    let tree = entry(
        "module",
        "pkg",
        vec![entry(
            "module",
            "pkg.mod",
            vec![
                entry(
                    "class",
                    "pkg.mod.C",
                    vec![entry("attribute", "pkg.mod.C.x", vec![])],
                ),
                entry("function", "pkg.mod.f", vec![]),
            ],
        )],
    );
    let places = BTreeMap::from([(
        "pkg.mod.C".to_string(),
        Place::Exact(Location {
            linked: false,
            file: "src/pkg/mod.py".into(),
            line: Some(4),
        }),
    )]);
    let root = Object::from_entry(&tree, "pkg", None, &places).unwrap();
    let module = &root.members["mod"];
    assert_eq!(root.place, Some(Place::Derived("pkg/__init__.py".into())));
    assert_eq!(module.place, Some(Place::File("src/pkg/mod.py".into())));
    assert_eq!(module.members["f"].place, module.place);
    assert_eq!(module.members["C"].place, places.get("pkg.mod.C").cloned());
    assert_eq!(
        module.members["C"].members["x"].place,
        Some(Place::File("src/pkg/mod.py".into()))
    );
}

#[test]
fn a_members_file_confirms_a_derived_module_file_only_when_it_ends_with_it() {
    let derived = Place::Derived("pkg/mod.py".into());
    let other = Place::File("src/pkg/other.py".into());
    let own = Place::File("src/pkg/mod.py".into());
    assert_eq!(derived.clone().confirmed(vec![&other]), derived);
    assert_eq!(derived.clone().confirmed(vec![&other, &own]), own);
    assert_eq!(own.clone().confirmed(vec![&other]), own);
}

#[test]
fn a_member_of_a_package_has_no_place_when_only_the_init_file_is_derived() {
    let package = Place::module("pkg", true);
    assert_eq!(package.inner(), None);
    let named = Place::File("src/pkg/__init__.py".into());
    assert_eq!(named.inner(), Some(named.clone()));
}

#[test]
fn a_line_is_added_to_a_named_and_to_a_derived_file() {
    let named = Place::File("src/pkg/mod.py".into()).on(7);
    assert_eq!(named.location().file, "src/pkg/mod.py");
    assert_eq!(named.location().line, Some(7));
    assert!(!named.derived());
    let derived = Place::Derived("pkg/mod.py".into()).on(9);
    assert_eq!(derived.location().line, Some(9));
    assert!(derived.derived());
}

#[test]
fn a_place_that_has_a_line_keeps_it() {
    let first = Place::File("a.py".into()).on(3);
    assert_eq!(first.clone().on(8), first);
}
