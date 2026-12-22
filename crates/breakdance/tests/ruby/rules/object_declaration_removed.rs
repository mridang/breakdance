//! The Ruby removal rule tests: inherited and moved members are not removals, and a removed class
//! is.

use super::fixtures::*;
use crate::common::{rdoc_call_seq_method, rdoc_method, rdoc_page};
use breakdance::languages::ruby::parser::adapt_html;
use breakdance::model::Kind;

#[test]
fn a_method_moved_to_the_superclass_is_not_a_removal() {
    let old = snapshot(vec![
        class("Client", None),
        method("Client", "hello", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![
        class("Base", None),
        method("Base", "hello", ModelVisibility::Public, vec![]),
        class("Client", Some("Base")),
    ]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_method_missing_from_every_ancestor_is_a_removal() {
    let old = snapshot(vec![
        class("Client", None),
        method("Client", "hello", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![class("Base", None), class("Client", Some("Base"))]);
    let found = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(
        messages(&found),
        ["The method hello was removed. Code that uses it fails."]
    );
    assert_eq!(found[0].rule, "OBJECT_DECLARATION_REMOVED");
    let fact = &found[0].facts;
    assert_eq!(fact.code, Code::DeclarationRemoved);
    assert_eq!(
        (fact.kind.as_str(), fact.name.as_str()),
        ("method", "hello")
    );
    assert_eq!(fact.owner.as_deref(), Some("Client"));
    assert_eq!(fact.package.as_deref(), Some("DemoLib"));
}

#[test]
fn a_removed_class_is_still_a_removal() {
    let old = snapshot(vec![class("Client", None)]);
    let new = snapshot(vec![]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_method_changing_scope_is_not_an_object_removal() {
    let old = snapshot(vec![method(
        "Client",
        "build",
        ModelVisibility::Public,
        vec![],
    )]);
    let new = snapshot(vec![singleton("Client", "build")]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_findings_namespace_is_the_enclosing_module() {
    let mut module = class("DemoLib", None);
    module.kind = Kind::Mixin;
    let mut client = class("DemoLib::Client", None);
    client.parent = Some("DemoLib".into());
    let old = snapshot(vec![
        module.clone(),
        client.clone(),
        method("DemoLib::Client", "hello", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![module, client]);

    let found = run("OBJECT_DECLARATION_REMOVED", &old, &new);

    assert_eq!(found[0].facts.namespace.as_deref(), Some("DemoLib"));
}

#[test]
fn adding_a_call_seq_to_a_method_is_not_a_removal() {
    let old = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_method("run", "()", "def run; end"),
    )])
    .unwrap();
    let new = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_call_seq_method("run", "def run; end"),
    )])
    .unwrap();
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
    assert!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).is_empty());
    assert!(run("PARAMETER_REQUIRED_ADDED", &old, &new).is_empty());
}

#[test]
fn a_method_with_a_call_seq_that_is_removed_is_still_a_removal() {
    let old = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_call_seq_method("run", "def run; end"),
    )])
    .unwrap();
    let new = adapt_html(&[&rdoc_page("YieldDoc", "")]).unwrap();
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_call_seq_method_that_gains_a_required_parameter_is_still_reported() {
    let page = |def: &str| adapt_html(&[&rdoc_page("YieldDoc", &rdoc_call_seq_method("run", def))]);
    let (old, new) = (
        page("def run(a); end").unwrap(),
        page("def run(a, b); end").unwrap(),
    );
    assert_eq!(run("PARAMETER_REQUIRED_ADDED", &old, &new).len(), 1);
}

#[test]
fn a_call_seq_method_that_loses_a_parameter_is_still_reported() {
    let old = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_method("run", "(a, b)", "def run(a, b); end"),
    )])
    .unwrap();
    let new = adapt_html(&[&rdoc_page(
        "YieldDoc",
        &rdoc_call_seq_method("run", "def run(a); end"),
    )])
    .unwrap();
    assert_eq!(run("PARAMETER_DECLARATION_REMOVED", &old, &new).len(), 1);
}

/// The old `Host` with a `moves` method of `old_vis`, and the new `Host` that includes `Mixin`, with
/// `Mixin` and the symbol `new` and the symbols `extra`.
fn mixed_in(old_vis: ModelVisibility, new: Symbol, extra: Vec<Symbol>) -> (Snapshot, Snapshot) {
    let old = snapshot(vec![
        class("Host", None),
        method("Host", "moves", old_vis, vec![]),
    ]);
    let mut symbols = vec![
        related(class("Host", None), "includes", "Mixin"),
        module("Mixin"),
        new,
    ];
    symbols.extend(extra);
    (old, snapshot(symbols))
}

#[test]
fn a_method_moved_to_an_included_module_is_not_a_removal() {
    let moved = method("Mixin", "moves", ModelVisibility::Public, vec![]);
    let (old, new) = mixed_in(ModelVisibility::Public, moved, vec![]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_method_moved_to_a_module_an_included_module_includes_is_not_a_removal() {
    let old = snapshot(vec![
        class("Host", None),
        method("Host", "moves", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![
        related(class("Host", None), "includes", "Outer"),
        related(module("Outer"), "includes", "Inner"),
        module("Inner"),
        method("Inner", "moves", ModelVisibility::Public, vec![]),
    ]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_method_moved_to_a_module_the_superclass_includes_is_not_a_removal() {
    let old = snapshot(vec![
        class("Host", None),
        method("Host", "moves", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![
        class("Host", Some("Base")),
        related(class("Base", None), "includes", "Mixin"),
        module("Mixin"),
        method("Mixin", "moves", ModelVisibility::Public, vec![]),
    ]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_method_the_included_module_lacks_is_a_removal() {
    let (old, new) = mixed_in(
        ModelVisibility::Public,
        method("Mixin", "other", ModelVisibility::Public, vec![]),
        vec![],
    );
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_method_whose_module_is_not_included_is_a_removal() {
    let old = snapshot(vec![
        class("Host", None),
        method("Host", "moves", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![
        class("Host", None),
        module("Mixin"),
        method("Mixin", "moves", ModelVisibility::Public, vec![]),
    ]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_method_that_is_private_or_protected_in_its_module_is_a_removal() {
    for narrowed in [ModelVisibility::Private, ModelVisibility::Protected] {
        let (old, new) = mixed_in(
            ModelVisibility::Public,
            method("Mixin", "moves", narrowed, vec![]),
            vec![],
        );
        assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
    }
}

#[test]
fn a_method_whose_module_version_needs_a_new_argument_is_a_removal() {
    let needing = method(
        "Mixin",
        "moves",
        ModelVisibility::Public,
        vec![param("a", ModelParam::Positional, false)],
    );
    let (old, new) = mixed_in(ModelVisibility::Public, needing, vec![]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn an_instance_method_does_not_stand_in_for_a_singleton_one_through_include() {
    let old = snapshot(vec![class("Host", None), singleton("Host", "moves")]);
    let new = snapshot(vec![
        related(class("Host", None), "includes", "Mixin"),
        module("Mixin"),
        method("Mixin", "moves", ModelVisibility::Public, vec![]),
    ]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_singleton_method_moved_to_an_extended_module_is_not_a_removal() {
    let old = snapshot(vec![class("Host", None), singleton("Host", "moves")]);
    let new = snapshot(vec![
        related(class("Host", None), "extends", "Mixin"),
        module("Mixin"),
        method("Mixin", "moves", ModelVisibility::Public, vec![]),
    ]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_singleton_method_is_not_provided_by_the_superclass_extend_record() {
    let old = snapshot(vec![
        class("Host", Some("Base")),
        singleton("Host", "build"),
    ]);
    let new = snapshot(vec![
        related(class("Host", Some("Base")), "extends", "Base"),
        class("Base", None),
        method("Base", "build", ModelVisibility::Public, vec![]),
    ]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_property_whose_module_version_is_read_only_is_a_removal() {
    let old = snapshot(vec![class("Host", None), property("Host", "value", false)]);
    let new = snapshot(vec![
        related(class("Host", None), "includes", "Mixin"),
        module("Mixin"),
        property("Mixin", "value", true),
    ]);
    assert_eq!(run("OBJECT_DECLARATION_REMOVED", &old, &new).len(), 1);
}

#[test]
fn a_protected_method_that_is_gone_is_a_removal() {
    let old = snapshot(vec![
        class("Host", None),
        method("Host", "guarded", ModelVisibility::Protected, vec![]),
    ]);
    let new = snapshot(vec![class("Host", None)]);
    let found = run("OBJECT_DECLARATION_REMOVED", &old, &new);
    assert_eq!(
        messages(&found),
        ["The method guarded was removed. Code that uses it fails."]
    );
}

#[test]
fn a_protected_method_that_moved_to_the_superclass_is_not_a_removal() {
    let old = snapshot(vec![
        class("Host", None),
        method("Host", "guarded", ModelVisibility::Protected, vec![]),
    ]);
    let new = snapshot(vec![
        class("Base", None),
        method("Base", "guarded", ModelVisibility::Protected, vec![]),
        class("Host", Some("Base")),
    ]);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_protected_method_made_public_or_still_there_is_not_a_removal() {
    let old = snapshot(vec![
        class("Host", None),
        method("Host", "guarded", ModelVisibility::Protected, vec![]),
    ]);
    for vis in [ModelVisibility::Public, ModelVisibility::Protected] {
        let new = snapshot(vec![
            class("Host", None),
            method("Host", "guarded", vis, vec![]),
        ]);
        assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
    }
}

#[test]
fn a_private_or_unknown_method_that_is_gone_is_not_a_removal() {
    for vis in [ModelVisibility::Private, ModelVisibility::Unknown] {
        let old = snapshot(vec![
            class("Host", None),
            method("Host", "hidden", vis, vec![]),
        ]);
        let new = snapshot(vec![class("Host", None)]);
        assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
    }
}

#[test]
fn a_protected_method_made_private_while_private_members_are_listed_is_narrowed() {
    let old = snapshot(vec![
        class("Host", None),
        method("Host", "guarded", ModelVisibility::Protected, vec![]),
    ]);
    let new = snapshot(vec![
        class("Host", None),
        method("Host", "guarded", ModelVisibility::Private, vec![]),
    ]);
    assert_eq!(run("OBJECT_VISIBILITY_NARROWED", &old, &new).len(), 1);
    assert!(run("OBJECT_DECLARATION_REMOVED", &old, &new).is_empty());
}

#[test]
fn a_removed_module_method_is_not_namespaced_by_its_own_module() {
    let mut outer = module("Lib");
    outer.parent = None;
    let mut util = module("Lib::Util");
    util.parent = Some("Lib".into());
    let mut run = method("Lib::Util", "run", ModelVisibility::Public, vec![]);
    run.parent = Some("Lib::Util".into());
    let old = snapshot(vec![outer.clone(), util.clone(), run]);
    let new = snapshot(vec![outer, util]);

    let found = run_removed(&old, &new);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.namespace.as_deref(), Some("Lib"));
    assert_eq!(found[0].facts.owner.as_deref(), Some("Lib::Util"));
}

#[test]
fn a_removed_singleton_method_of_a_top_level_module_has_no_namespace() {
    let util = module("Util");
    let old = snapshot(vec![util.clone(), singleton("Util", "gone")]);
    let new = snapshot(vec![util]);

    let found = run_removed(&old, &new);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.namespace, None);
}

#[test]
fn a_removed_module_is_still_namespaced_by_its_enclosing_module() {
    let outer = module("Lib");
    let mut util = module("Lib::Util");
    util.parent = Some("Lib".into());
    let old = snapshot(vec![outer.clone(), util]);
    let new = snapshot(vec![outer]);

    let found = run_removed(&old, &new);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.namespace.as_deref(), Some("Lib"));
}

#[test]
fn a_removed_class_is_reported_once_without_its_members() {
    let old = snapshot(vec![
        class("Gone", None),
        method("Gone", "run", ModelVisibility::Public, vec![]),
        singleton("Gone", "build"),
        property("Gone", "value", false),
    ]);
    let new = snapshot(vec![]);

    let found = run_removed(&old, &new);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].facts.name, "Gone");
}

#[test]
fn a_removed_module_is_reported_once_without_its_methods() {
    let old = snapshot(vec![
        module("Gone"),
        method("Gone", "run", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![]);
    assert_eq!(run_removed(&old, &new).len(), 1);
}

#[test]
fn a_removed_nested_class_is_reported_once_and_its_outer_class_keeps_its_members() {
    let outer = class("Outer", None);
    let mut inner = class("Outer::Inner", None);
    inner.parent = Some("Outer".into());
    let old = snapshot(vec![
        outer.clone(),
        inner,
        method("Outer", "kept", ModelVisibility::Public, vec![]),
        method("Outer::Inner", "run", ModelVisibility::Public, vec![]),
        method("Outer", "gone", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![
        outer,
        method("Outer", "kept", ModelVisibility::Public, vec![]),
    ]);

    let names: Vec<String> = run_removed(&old, &new)
        .into_iter()
        .map(|f| f.facts.name)
        .collect();

    assert_eq!(names, ["Inner", "gone"]);
}

#[test]
fn a_method_removed_from_a_class_that_stays_is_still_reported() {
    let old = snapshot(vec![
        class("Stays", None),
        method("Stays", "run", ModelVisibility::Public, vec![]),
    ]);
    let new = snapshot(vec![class("Stays", None)]);
    assert_eq!(run_removed(&old, &new).len(), 1);
}

fn run_removed(old: &Snapshot, new: &Snapshot) -> Vec<breakdance::ir::rule::Finding> {
    run("OBJECT_DECLARATION_REMOVED", old, new)
}
