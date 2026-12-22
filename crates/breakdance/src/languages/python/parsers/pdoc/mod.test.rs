//! Unit tests for the pdoc reader: the file a package's objects are placed in.

use super::*;

/// An entry of `kind` at `path`, holding `members`.
fn entry(kind: &'static str, path: &str, members: Vec<Entry<PySig>>) -> Entry<PySig> {
    Entry {
        members,
        ..Entry::new(kind, path.to_string(), vec![], PySig::default())
    }
}

#[test]
fn an_object_of_a_package_module_is_placed_in_its_init_file() {
    let package = entry(
        "module",
        "pkg",
        vec![
            entry("function", "pkg.f", vec![]),
            entry("class", "pkg.C", vec![entry("function", "pkg.C.m", vec![])]),
            entry("module", "pkg.sub", vec![]),
        ],
    );
    let places = packaged(&[package]);
    let init = Place::Derived("pkg/__init__.py".into());
    assert_eq!(places.get("pkg.f"), Some(&init));
    assert_eq!(places.get("pkg.C.m"), Some(&init));
    assert_eq!(places.get("pkg.sub"), None);
}

#[test]
fn a_function_of_a_package_gets_the_init_file_in_the_snapshot() {
    let package = entry(
        "module",
        "pkg",
        vec![
            entry("function", "pkg.f", vec![]),
            entry("module", "pkg.sub", vec![]),
        ],
    );
    let places = packaged(&[entry(
        "module",
        "pkg",
        vec![
            entry("function", "pkg.f", vec![]),
            entry("module", "pkg.sub", vec![]),
        ],
    )]);
    let objects = module_tree::objects(vec![package], &places).unwrap();
    let file = objects["pkg"].members["f"]
        .place
        .as_ref()
        .map(Place::location);
    assert_eq!(file.map(|l| l.file), Some("pkg/__init__.py".to_string()));
}

/// pdoc 15.0.4's pages of a package that re-exports a class and of the module that declares it.
const PACKAGE: &str =
    include_str!("../../../../../tests/fixtures/python/samples/pdoc/reexport/pk.html");
const MODULE: &str =
    include_str!("../../../../../tests/fixtures/python/samples/pdoc/reexport/core.html");

#[test]
fn the_members_of_a_reexported_class_are_read_once_at_the_declaring_module() {
    let snapshot = adapt_html(&[PACKAGE, MODULE]).unwrap();
    let ids: Vec<&str> = snapshot.symbols.iter().map(|s| s.id.as_str()).collect();
    assert!(ids.contains(&"pk.core.Holder.helper"));
    assert!(!ids.contains(&"pk.Holder.helper"));
    assert!(ids.contains(&"pk.Holder"));
}
