//! Unit tests for `types`, kept beside the code they check.

use super::*;

/// The links of a page of `demo` that shows `Item` and `Rc`.
fn links() -> BTreeMap<String, String> {
    [
        ("Item", "demo::Item"),
        ("Rc", "alloc::rc::Rc"),
        ("Ext", "other::Ext"),
    ]
    .map(|(t, p)| (t.to_string(), p.to_string()))
    .into()
}

/// A linked name resolves to the crate it belongs to.
#[test]
fn a_linked_name_resolves_to_its_crate() {
    let links = links();
    let types = Types::new("demo", &links);
    let item = types.parse("Item");
    assert_eq!(
        (item.origin, item.target.as_deref()),
        (Origin::Internal, Some("demo::Item"))
    );
    assert_eq!(types.parse("Rc<u8>").origin, Origin::Builtin);
    assert_eq!(types.parse("Ext").origin, Origin::External);
}

/// Primitives and the generic parameters in scope are builtin; anything else is unknown.
#[test]
fn primitives_and_parameters_resolve_without_links() {
    let links = links();
    let types = Types::new("demo", &links).with(&Generic::list("T"));
    assert_eq!(types.parse("u8").origin, Origin::Builtin);
    assert_eq!(types.parse("&T").origin, types.parse("T").origin);
    assert_ne!(types.parse("Other").origin, Origin::Internal);
}

/// `Self` names the owner, and type arguments are read the same way.
#[test]
fn self_names_the_owner_and_arguments_are_read() {
    let links = links();
    let types = Types::new("demo", &links).with_self("demo::Item");
    let parsed = types.parse("Vec<Self>");
    assert_eq!(parsed.args[0].target.as_deref(), Some("demo::Item"));
}
