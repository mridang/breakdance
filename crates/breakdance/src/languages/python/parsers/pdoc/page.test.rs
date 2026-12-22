use super::*;
use crate::languages::python::model::{ArgKind, NOT_TOTAL};

/// pdoc 15.0.4's page for a module with a class, a method of each kind, a property, a frozen
/// dataclass, a function with every parameter kind and a module attribute.
const RICH: &str = include_str!("../../../../../tests/fixtures/python/samples/pdoc/richpkg.html");

/// The module the rich page documents.
fn module() -> Entry<PySig> {
    read(RICH).expect("a pdoc module page")
}

/// The entry at `path` in `entries` or any of their members, which must be there.
fn find<'a>(entries: &'a [Entry<PySig>], path: &str) -> &'a Entry<PySig> {
    entries
        .iter()
        .find_map(|e| {
            if e.path == path {
                Some(e)
            } else {
                find_in(&e.members, path)
            }
        })
        .expect("the object is on the page")
}

/// The entry at `path` in `entries` or any of their members, if there is one.
fn find_in<'a>(entries: &'a [Entry<PySig>], path: &str) -> Option<&'a Entry<PySig>> {
    entries.iter().find_map(|e| {
        if e.path == path {
            Some(e)
        } else {
            find_in(&e.members, path)
        }
    })
}

/// The parameter names of an entry, in order.
fn names(e: &Entry<PySig>) -> Vec<&str> {
    e.sig.params.iter().map(|p| p.name.as_str()).collect()
}

#[test]
fn module_reads_its_dotted_path_and_docstring() {
    let module = module();
    assert_eq!(module.path, "richpkg");
    assert_eq!(module.kind, "module");
    assert_eq!(
        module.docs.as_deref(),
        Some("Rich fixture module for the pdoc reader.")
    );
}

#[test]
fn page_that_names_no_pdoc_is_not_read() {
    let page = "<html><body><section class=\"module-info\"><h1 class=\"modulename\">m</h1>\
        </section></body></html>";
    assert!(read(page).is_none());
}

#[test]
fn class_reads_its_bases_in_declaration_order() {
    let module = module();
    assert_eq!(
        find(&module.members, "richpkg.Child").bases,
        ["Base", "Mixin"]
    );
}

#[test]
fn classmethod_keeps_its_receiver_and_is_labelled() {
    let module = module();
    let make = find(&module.members, "richpkg.Base.make");
    assert_eq!(names(make), ["cls", "n"]);
    assert_eq!(make.labels, ["classmethod"]);
}

#[test]
fn staticmethod_has_no_receiver_and_is_labelled() {
    let module = module();
    let stat = find(&module.members, "richpkg.Base.stat");
    assert_eq!(names(stat), ["v"]);
    assert_eq!(stat.labels, ["staticmethod"]);
}

#[test]
fn property_is_a_function_that_returns_its_annotation() {
    let module = module();
    let size = find(&module.members, "richpkg.Base.size");
    assert_eq!(size.kind, "function");
    assert_eq!(size.labels, ["property"]);
    assert_eq!(size.sig.returns.as_deref(), Some("int"));
    assert!(size.sig.params.is_empty());
}

#[test]
fn method_reads_every_parameter_kind_with_defaults_and_return() {
    let module = module();
    let run = find(&module.members, "richpkg.Base.run");
    let kinds: Vec<ArgKind> = run.sig.params.iter().map(|p| p.kind).collect();
    assert_eq!(
        kinds,
        [
            ArgKind::PositionalOnly,
            ArgKind::PositionalOnly,
            ArgKind::PositionalOrKeyword,
            ArgKind::VariadicPositional,
            ArgKind::KeywordOnly,
            ArgKind::VariadicKeyword,
        ]
    );
    assert_eq!(run.sig.params[2].default.as_deref(), Some("'x'"));
    assert_eq!(run.sig.params[4].default.as_deref(), Some("False"));
    assert_eq!(run.sig.returns.as_deref(), Some("Optional[int]"));
}

#[test]
fn constructor_gets_the_receiver_pdoc_leaves_out() {
    let module = module();
    let init = find(&module.members, "richpkg.Point.__init__");
    assert_eq!(names(init), ["self", "x", "y"]);
}

#[test]
fn frozen_dataclass_field_is_labelled_frozen() {
    let module = module();
    let x = find(&module.members, "richpkg.Point.x");
    assert_eq!(x.kind, "attribute");
    assert_eq!(x.labels, ["frozen"]);
    assert_eq!(x.sig.annotation.as_deref(), Some("int"));
}

#[test]
fn attribute_reads_its_default_value() {
    let module = module();
    let y = find(&module.members, "richpkg.Point.y");
    assert_eq!(y.sig.value.as_deref(), Some("0"));
}

#[test]
fn module_attribute_reads_annotation_and_value() {
    let module = module();
    let limit = find(&module.members, "richpkg.LIMIT");
    assert_eq!(limit.kind, "attribute");
    assert_eq!(limit.sig.annotation.as_deref(), Some("int"));
    assert_eq!(limit.sig.value.as_deref(), Some("10"));
}

#[test]
fn module_function_reads_parameters_and_return() {
    let module = module();
    let helper = find(&module.members, "richpkg.helper");
    assert_eq!(helper.kind, "function");
    assert_eq!(names(helper), ["value", "count"]);
    assert_eq!(helper.sig.params[0].annotation.as_deref(), Some("str"));
    assert_eq!(helper.sig.params[1].default.as_deref(), Some("3"));
    assert_eq!(helper.sig.returns.as_deref(), Some("list"));
}

/// pdoc 15.0.4's page for `pkg.mod`, with functions, decorated members, a property, a nested class
/// and variables at both levels.
const LINES: &str = include_str!("../../../../../tests/fixtures/python/samples/pdoc/lines.html");

#[test]
fn objects_are_on_the_lines_the_module_source_declares_them_on() {
    let found = lines(LINES);
    let cases = [
        ("LIMIT", 6),
        ("plain", 10),
        ("cached", 16),
        ("Thing", 21),
        ("Thing.size", 24),
        ("Thing.__init__", 27),
        ("Thing.run", 31),
        ("Thing.make", 36),
        ("Thing.name", 41),
        ("Thing.Inner", 45),
        ("Thing.Inner.depth", 48),
    ];
    for (name, line) in cases {
        assert_eq!(found.get(&format!("pkg.mod.{name}")), Some(&line), "{name}");
    }
}

#[test]
fn page_without_the_module_source_gives_no_lines() {
    let page = LINES.replace("pdoc-code", "no-code");
    assert!(lines(&page).is_empty());
}

/// pdoc 15.0.4's page for a module with an async function, an abstract method and an async method.
const MODIFIERS: &str =
    include_str!("../../../../../tests/fixtures/python/samples/pdoc/reexport/core.html");

#[test]
fn an_async_function_is_labelled_async() {
    let module = read(MODIFIERS).expect("a pdoc module page");
    assert_eq!(
        find(&module.members, "pk.core.sync_to_async").labels,
        ["async"]
    );
    assert!(find(&module.members, "pk.core.plain").labels.is_empty());
}

#[test]
fn an_abstract_method_is_labelled_abstractmethod() {
    let module = read(MODIFIERS).expect("a pdoc module page");
    assert!(find(&module.members, "pk.core.Holder.helper").labels == ["abstractmethod"]);
}

#[test]
fn a_nested_class_is_a_member_of_the_class_it_is_written_in() {
    let module = read(LINES).expect("a pdoc module page");
    let thing = find(&module.members, "pkg.mod.Thing");
    assert!(
        thing
            .members
            .iter()
            .any(|m| m.path == "pkg.mod.Thing.Inner")
    );
    assert!(
        module
            .members
            .iter()
            .all(|m| m.path != "pkg.mod.Thing.Inner")
    );
    assert!(find_in(&module.members, "pkg.mod.Thing.Inner.depth").is_some());
}

/// pdoc 15.0.4's page for a package with a property that is abstract, and a typed dictionary
/// that is declared with `total=False`.
const NB: &str = include_str!("../../../../../tests/fixtures/python/samples/pdoc/nb/new.html");

#[test]
fn an_abstract_property_is_labelled_abstractmethod_from_its_source() {
    let module = read(NB).expect("a pdoc module page");
    let two = find(&module.members, "spk.Abc.two");
    assert_eq!(two.labels, ["abstractmethod", "property"]);
}

#[test]
fn a_plain_property_gets_no_label_beyond_property() {
    let module = read(RICH).expect("a pdoc module page");
    let size = find(&module.members, "richpkg.Base.size");
    assert_eq!(size.labels, ["property"]);
}

#[test]
fn a_class_declared_with_total_false_is_labelled_not_total() {
    let module = read(NB).expect("a pdoc module page");
    assert!(
        find(&module.members, "spk.Typed")
            .labels
            .contains(&NOT_TOTAL.to_string())
    );
    assert!(find(&module.members, "spk.BadTyped").labels.is_empty());
}
