//! Unit tests for the module pages: a member that a page shows through an import is read once.

use super::*;
use crate::model::Location;

/// An entry of `kind` at `path`, holding `members`.
fn entry(kind: &'static str, path: &str, members: Vec<Entry<PySig>>) -> Entry<PySig> {
    Entry {
        members,
        ..Entry::new(kind, path.to_string(), vec![], PySig::default())
    }
}

/// The place a source block gives a class in `file`.
fn at(file: &str) -> Place {
    Place::Exact(Location {
        linked: false,
        file: file.into(),
        line: Some(3),
    })
}

/// The objects of two modules of `pkg`, where `pkg.admin` shows the class `pkg.models.C` that its
/// source block places in `pkg/models.py`.
fn objects(shown: &str) -> BTreeMap<String, Object> {
    let modules = vec![
        entry(
            "module",
            "pkg.models",
            vec![entry("class", "pkg.models.C", vec![])],
        ),
        entry(
            "module",
            "pkg.admin",
            vec![entry("class", &format!("pkg.admin.{shown}"), vec![])],
        ),
    ];
    let places = BTreeMap::from([
        ("pkg.models.C".to_string(), at("pkg/models.py")),
        (format!("pkg.admin.{shown}"), at("pkg/models.py")),
    ]);
    module_tree::objects(modules, &places).unwrap()
}

#[test]
fn a_class_shown_through_an_import_is_kept_only_in_the_module_that_defines_it() {
    let mut objects = objects("C");
    let defined = ModulePages::defined(&objects);
    objects
        .values_mut()
        .for_each(|object| ModulePages::without_imports(object, &defined));
    let pkg = &objects["pkg"];
    assert!(pkg.members["admin"].members.is_empty());
    assert!(pkg.members["models"].members.contains_key("C"));
}

#[test]
fn a_class_with_a_name_no_other_module_defines_is_kept() {
    let mut objects = objects("Other");
    let defined = ModulePages::defined(&objects);
    objects
        .values_mut()
        .for_each(|object| ModulePages::without_imports(object, &defined));
    assert!(
        objects["pkg"].members["admin"]
            .members
            .contains_key("Other")
    );
}

#[test]
fn a_class_a_package_re_exports_is_kept_in_the_package_marked_as_a_re_export() {
    let modules = vec![entry(
        "module",
        "pkg",
        vec![
            entry("class", "pkg.C", vec![entry("function", "pkg.C.m", vec![])]),
            entry(
                "module",
                "pkg.models",
                vec![entry("class", "pkg.models.C", vec![])],
            ),
        ],
    )];
    let places = BTreeMap::from([
        ("pkg.C".to_string(), at("pkg/models.py")),
        ("pkg.models.C".to_string(), at("pkg/models.py")),
    ]);
    let mut objects = module_tree::objects(modules, &places).unwrap();
    let defined = ModulePages::defined(&objects);
    objects
        .values_mut()
        .for_each(|object| ModulePages::without_imports(object, &defined));
    let kept = &objects["pkg"].members["C"];
    assert!(kept.reexport);
    assert!(kept.members.contains_key("m"));
    assert!(!objects["pkg"].members["models"].members["C"].reexport);
    let file = kept.place.as_ref().map(|place| place.location().file);
    assert_eq!(file.as_deref(), Some("pkg/__init__.py"));
    assert!(objects["pkg"].members["models"].members.contains_key("C"));
}

/// The line each of `names` has in the objects read from `page`, a page of the module `pkg.mod`.
fn lines(page: &str, names: &[&str]) -> Vec<Option<u32>> {
    let objects = ModulePages(&[page]).read().unwrap();
    let module = &objects["pkg"].members["mod"];
    names
        .iter()
        .map(|name| {
            let object = name.split('.').fold(module, |o, n| &o.members[n]);
            object.place.as_ref().and_then(|p| p.location().line)
        })
        .collect()
}

/// mkdocstrings-python's page for `pkg.mod`, with numbered source blocks.
const NUMBERED: &str = include_str!("../../../../../tests/fixtures/python/samples/html/lines.html");

/// The same module's page from a site built without Pygments, which numbers no lines.
const UNNUMBERED: &str =
    include_str!("../../../../../tests/fixtures/python/samples/html/lines-unnumbered.html");

#[test]
fn functions_classes_and_methods_are_on_their_def_or_class_line() {
    let names = [
        "plain",
        "cached",
        "Thing",
        "Thing.__init__",
        "Thing.run",
        "Thing.make",
        "Thing.Inner",
    ];
    let expected = [10, 16, 21, 27, 31, 36, 45].map(Some);
    assert_eq!(lines(NUMBERED, &names), expected);
}

#[test]
fn class_attributes_are_on_the_line_their_class_source_declares_them_on() {
    let names = ["Thing.size", "Thing.Inner.depth"];
    assert_eq!(lines(NUMBERED, &names), [Some(24), Some(48)]);
}

#[test]
fn a_module_variable_has_no_line() {
    assert_eq!(lines(NUMBERED, &["LIMIT"]), [None]);
}

#[test]
fn source_blocks_without_numbers_give_no_lines() {
    let names = ["plain", "Thing", "Thing.run", "Thing.size"];
    assert_eq!(lines(UNNUMBERED, &names), [None; 4]);
}
