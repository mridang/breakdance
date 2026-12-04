//! Unit tests for `signature`, kept beside the private code they check.

use super::*;

#[test]
/// A USR is classified by the module it names: the analysed set is internal, the standard library
/// builtin, and anything else external.
fn classify_follows_the_analysed_module_set() {
    let own: BTreeSet<String> = ["Mine", "Sibling"].iter().map(|m| m.to_string()).collect();
    assert_eq!(classify("s:4Mine3FooV", &own), Origin::Internal);
    assert_eq!(classify("s:7Sibling3BarV", &own), Origin::Internal);
    assert_eq!(classify("s:3Dep7HeadersV", &own), Origin::External);
    assert_eq!(classify("s:5Swift6StringV", &own), Origin::Builtin);
    assert_eq!(classify("s:SS", &own), Origin::Builtin);
    assert_eq!(classify("c:objc(cs)NSObject", &own), Origin::External);
}

#[test]
/// A mangled name demangles to its dotted identifiers, and needs at least two of them.
fn demangle_joins_the_length_prefixed_identifiers() {
    assert_eq!(
        demangle("s:18TestcontainersCore18WaitStrategyTargetP").as_deref(),
        Some("TestcontainersCore.WaitStrategyTarget")
    );
    assert_eq!(demangle("s:3Foo"), None);
}

#[test]
/// Splitting ignores separators inside brackets and keeps a trailing piece only when it is not
/// empty, or follows a separator.
fn split_top_respects_brackets_and_trailing_pieces() {
    assert_eq!(split_top("a, b<c, d>, e", ','), ["a", "b<c, d>", "e"]);
    assert_eq!(split_top("a,", ','), ["a", ""]);
    assert!(split_top("", ',').is_empty());
}

#[test]
/// The search for a pattern skips matches inside brackets.
fn find_top_skips_matches_inside_brackets() {
    assert_eq!(find_top("f(a: b) -> c", "->"), Some(8));
    assert_eq!(find_top("(a -> b)", "->"), None);
}

#[test]
/// An optional type is nullable, and its element type is unwrapped from the collection form.
fn make_type_reads_optional_and_collection_forms() {
    let lookup = BTreeMap::new();
    let ids = BTreeMap::new();
    let own = BTreeSet::new();
    let optional = make_type("[Int]?", &lookup, &ids, &own);
    assert_eq!(optional.nullable, Some(true));
    assert_eq!(optional.origin, Origin::Builtin);
    assert_eq!(optional.args.len(), 1);
    assert_eq!(optional.args[0].text, "Int");
}

#[test]
/// A generic parameter in scope is a type parameter, not a named type.
fn a_generic_parameter_in_scope_is_a_type_parameter() {
    let lookup = BTreeMap::from([("T".to_string(), TYPE_PARAM.to_string())]);
    let ids = BTreeMap::new();
    let own = BTreeSet::new();
    let t = make_type("T", &lookup, &ids, &own);
    assert_eq!(t.origin, Origin::TypeParam);
    assert_eq!(t.target, None);
}
