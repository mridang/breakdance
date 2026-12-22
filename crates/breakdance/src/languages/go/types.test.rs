//! Unit tests for `types`, kept beside the code they check.

use super::*;
use crate::base::convert::names::OwnMatch;

/// The names of module `ex.com/m`, which declares `ex.com/m/p.Box`.
fn names() -> Names {
    let names = Names::new("ex.com/m").with_own_match(OwnMatch::UnderOrSelf);
    names.with_declared(["ex.com/m/p.Box".to_string()])
}

/// The links of a page: `dep.T` points at its package's `T`.
fn links() -> BTreeMap<String, String> {
    BTreeMap::from([("dep.T".to_string(), "ex.com/dep.T".to_string())])
}

/// A bare name joins the package, unless it is linked, predeclared or a type parameter.
#[test]
fn bare_names_are_qualified() {
    let (names, links) = (names(), links());
    let types = Types::new(&names, "ex.com/m/p", &links);
    let scope = ["K".to_string()];
    let read = |text: &str| types.read(text, &scope).text;
    assert_eq!(read("map[string][]*Box"), "map[string][]*ex.com/m/p.Box");
    assert_eq!(read("func(K) dep.T"), "func(K) ex.com/dep.T");
    assert_eq!(read(" io.Reader "), "io.Reader");
}

/// A name followed by `(` is a call, not a type.
#[test]
fn a_called_name_is_not_qualified() {
    let (names, links) = (names(), links());
    let types = Types::new(&names, "ex.com/m/p", &links);
    assert_eq!(
        types.read("interface{ M(int) }", &[]).text,
        "interface{ M(int) }"
    );
}

/// The origin comes from the named type past its prefixes.
#[test]
fn the_origin_follows_the_named_type() {
    let (names, links) = (names(), links());
    let types = Types::new(&names, "ex.com/m/p", &links);
    let origin = |text: &str| types.reference(text, &["T".to_string()]).origin;
    assert_eq!(origin("[]T"), Origin::TypeParam);
    assert_eq!(origin("*ex.com/m/p.Box"), Origin::Internal);
    assert_eq!(origin("ex.com/dep.T"), Origin::External);
    assert_eq!(origin("<-chan io.Reader"), Origin::Builtin);
    assert_eq!(origin("int"), Origin::Builtin);
    assert_eq!(origin("untyped float"), Origin::Builtin);
    assert_eq!(origin("func()"), Origin::Unknown);
}

/// A declared type is the target, a pointer is nullable, and arguments are read in turn.
#[test]
fn a_reference_has_its_target_and_arguments() {
    let (names, links) = (names(), links());
    let types = Types::new(&names, "ex.com/m/p", &links);
    let box_ref = types.reference("*ex.com/m/p.Box[int, ex.com/m/p.Other]", &[]);
    assert_eq!(box_ref.target.as_deref(), Some("ex.com/m/p.Box"));
    assert_eq!(box_ref.nullable, Some(true));
    assert_eq!(box_ref.args.len(), 2);
    assert_eq!(box_ref.args[1].origin, Origin::Internal);
    assert_eq!(box_ref.args[1].target, None);
}

/// A func type is read without the names of its parameters, so renaming one changes nothing.
#[test]
fn a_func_type_is_read_without_parameter_names() {
    let (names, links) = (names(), links());
    let types = Types::new(&names, "ex.com/m/p", &links);
    assert_eq!(
        types.read("func(a int)", &[]).text,
        types.read("func(b int)", &[]).text
    );
    assert_ne!(
        types.read("func(a int)", &[]).text,
        types.read("func(a string)", &[]).text
    );
}
