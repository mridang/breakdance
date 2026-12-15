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
