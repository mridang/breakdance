//! Unit tests for `equivalence`, kept beside the code they check.

use super::*;
use crate::ir::rules::core::param::Param;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::type_param::TypeParam;
use std::collections::{BTreeMap, BTreeSet};

/// A public function named `f` with the given parameters, written result and type parameters.
fn function(params: &[(&str, &str)], returns: Option<&str>, generics: Vec<TypeParam>) -> Symbol {
    of_kind("function", params, returns, generics)
}

/// A public callable of the given source kind named `f`.
fn of_kind(
    kind: &str,
    params: &[(&str, &str)],
    returns: Option<&str>,
    generics: Vec<TypeParam>,
) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.f".into(),
        name: "f".into(),
        kind: None,
        source_kind: kind.into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let params = params
        .iter()
        .enumerate()
        .map(|(at, (name, ty))| Param::new(at as i64, name.to_string(), Some(ty.to_string())))
        .collect();
    let shape = Shape::new(BTreeSet::new(), Vec::new(), generics, BTreeMap::new());
    Symbol::new(row, Some(returns.map(String::from)), false, params).with_shape(shape)
}

/// A public struct `Buf` with one const parameter `name` of type `usize`, with the given default.
fn konst_container(name: &str, default: Option<&str>) -> Symbol {
    let row = SymbolRow {
        id: 1,
        qualified: "pkg.Buf".into(),
        name: "Buf".into(),
        kind: None,
        source_kind: "struct".into(),
        visibility: Some("public".into()),
        internal: false,
        deprecated: false,
        parent_id: None,
        parent_name: None,
        value: None,
        type_text: None,
        file: None,
        line: None,
    };
    let consts = format!("{{\"{name}\":\"usize\"}}");
    let attributes = BTreeMap::from([("ext.const_params".to_string(), consts)]);
    let mut param = TypeParam::new(name.into(), vec![]);
    if let Some(default) = default {
        param = param.with_default(Some(default.into()));
    }
    let shape = Shape::new(BTreeSet::new(), Vec::new(), vec![param], attributes);
    Symbol::new(row, None, false, Vec::new()).with_shape(shape)
}

/// A type parameter named `name` with the given bounds.
fn generic(name: &str, bounds: &[&str]) -> TypeParam {
    TypeParam::new(name.into(), bounds.iter().map(|b| b.to_string()).collect())
}

/// A plain text that is identical on both sides is the same written type.
#[test]
fn identical_text_is_the_same_type() {
    let old = function(&[], Some("u8"), vec![]);
    assert!(same_written(&old, &old, "u8", "u8"));
}

/// A type parameter renamed in place is the same type, the parameter's uses renamed with it.
#[test]
fn a_renamed_type_parameter_is_the_same_type() {
    let old = function(&[("t", "T")], Some("(T, T)"), vec![generic("T", &[])]);
    let new = function(&[("t", "X")], Some("(X, X)"), vec![generic("X", &[])]);
    assert!(same_written(&old, &new, "T", "X"));
    assert!(same_written(&old, &new, "(T, T)", "(X, X)"));
}

/// Two different types stay different even after a rename.
#[test]
fn a_different_type_is_not_the_same_after_a_rename() {
    let old = function(&[("t", "T")], None, vec![generic("T", &[])]);
    let new = function(&[("t", "X")], None, vec![generic("X", &[])]);
    assert!(!same_written(&old, &new, "T", "u8"));
}

/// A reference whose lifetime is named but elided to the same meaning is the same type.
#[test]
fn an_explicit_lifetime_equal_to_elision_is_the_same_type() {
    let old = function(&[("s", "&str")], Some("&str"), vec![]);
    let new = function(
        &[("s", "&'a str")],
        Some("&'a str"),
        vec![generic("'a", &[])],
    );
    assert!(same_written(&old, &new, "&str", "&'a str"));
    assert!(same_written(&old, &new, "&str", "&str"));
}

/// An explicit lifetime is not the same as elision when the function takes two references, since
/// elision could give the output a different lifetime.
#[test]
fn an_explicit_lifetime_with_two_references_is_not_the_same() {
    let old = function(&[("s", "&str"), ("t", "&str")], Some("&str"), vec![]);
    let new = function(
        &[("s", "&'a str"), ("t", "&str")],
        Some("&'a str"),
        vec![generic("'a", &[])],
    );
    assert!(!same_written(&old, &new, "&str", "&'a str"));
}

/// A method's elided output lifetime comes from `&self`, so the explicit form is not the same.
#[test]
fn an_explicit_lifetime_on_a_method_is_not_the_same() {
    let old = of_kind("method", &[("s", "&str")], Some("&str"), vec![]);
    let new = function(
        &[("s", "&'a str")],
        Some("&'a str"),
        vec![generic("'a", &[])],
    );
    assert!(!same_written(&old, &new, "&str", "&'a str"));
}

/// An `impl Trait` argument made a named type parameter with the same bounds is the same type.
#[test]
fn an_impl_argument_named_with_the_same_bounds_is_the_same_type() {
    let old = function(&[("items", "impl IntoIterator<Item = u32>")], None, vec![]);
    let new = function(
        &[("items", "I")],
        None,
        vec![generic("I", &["IntoIterator<Item = u32>"])],
    );
    assert!(same_written(
        &old,
        &new,
        "impl IntoIterator<Item = u32>",
        "I"
    ));
}

/// A named type parameter that is given other bounds is a different type.
#[test]
fn an_impl_argument_named_with_other_bounds_is_not_the_same() {
    let old = function(&[("items", "impl IntoIterator<Item = u32>")], None, vec![]);
    let new = function(
        &[("items", "I")],
        None,
        vec![generic("I", &["IntoIterator<Item = u64>"])],
    );
    assert!(!same_written(
        &old,
        &new,
        "impl IntoIterator<Item = u32>",
        "I"
    ));
}

/// A named type becoming an `impl Trait` argument is not the same, since callers could name it.
#[test]
fn a_named_argument_made_an_impl_argument_is_not_the_same() {
    let old = function(
        &[("items", "I")],
        None,
        vec![generic("I", &["IntoIterator<Item = u32>"])],
    );
    let new = function(&[("items", "impl IntoIterator<Item = u32>")], None, vec![]);
    assert!(!same_written(
        &old,
        &new,
        "I",
        "impl IntoIterator<Item = u32>"
    ));
}

/// A member type that names a const parameter with a default is the same type as the one that
/// spells the default, because the bare name means the default.
#[test]
fn a_member_type_naming_a_defaulted_const_is_the_same_as_its_default() {
    let container = konst_container("N", Some("4"));
    assert!(same_under_defaults(Some(&container), "[u8; 4]", "[u8; N]"));
}

/// A member type that names a const parameter with no default is a different type.
#[test]
fn a_member_type_naming_an_undefaulted_const_is_not_the_same() {
    let container = konst_container("N", None);
    assert!(!same_under_defaults(Some(&container), "[u8; 4]", "[u8; N]"));
}

/// Without a container, two member types are the same only when they are spelled the same.
#[test]
fn a_member_type_without_a_container_must_match_exactly() {
    assert!(!same_under_defaults(None, "[u8; 4]", "[u8; N]"));
    assert!(same_under_defaults(None, "[u8; 4]", "[u8; 4]"));
}

/// A `&str` argument widened to `impl AsRef<str>` still takes every value it took before, since
/// `&str` implements the bound.
#[test]
fn a_str_argument_widened_to_impl_as_ref_is_the_same_argument() {
    assert!(widened_argument("&str", "impl AsRef<str>"));
}

/// A `String` argument widened to `impl Into<String>` takes every value it took before.
#[test]
fn a_string_argument_widened_to_impl_into_is_the_same_argument() {
    assert!(widened_argument("String", "impl Into<String>"));
}

/// A `u8` argument widened to `impl AsRef<str>` refuses the values it took before, so it is not
/// the same argument.
#[test]
fn a_number_argument_widened_to_impl_as_ref_is_not_the_same_argument() {
    assert!(!widened_argument("u8", "impl AsRef<str>"));
}

/// A widening to a bound the old type is not known to implement is not the same argument.
#[test]
fn a_str_argument_widened_to_an_unknown_bound_is_not_the_same_argument() {
    assert!(!widened_argument("&str", "impl Iterator<Item = u8>"));
}

/// A `&mut` argument that became the shared reference of the same type still takes every argument,
/// since a `&mut` coerces to `&`.
#[test]
fn a_mutable_reference_argument_made_shared_is_relaxed() {
    assert!(relaxed_argument("&mut u32", "&u32"));
    assert!(relaxed_argument("&'a mut Vec<u8>", "&'a Vec<u8>"));
}

/// A shared reference argument that became `&mut` refuses the shared references it took, and a
/// different pointee is another type.
#[test]
fn a_shared_reference_argument_made_mutable_is_not_relaxed() {
    assert!(!relaxed_argument("&u32", "&mut u32"));
    assert!(!relaxed_argument("&mut u32", "&u64"));
    assert!(!relaxed_argument("Vec<&mut u32>", "Vec<&u32>"));
}

/// An argument that lost a `Send` or `Sync` bound takes every value it took, and one that gained
/// the bound refuses the values that lack it.
#[test]
fn an_argument_that_lost_an_auto_trait_is_relaxed() {
    assert!(relaxed_argument("Box<dyn Fn() + Send>", "Box<dyn Fn()>"));
    assert!(relaxed_argument(
        "Box<dyn Fn() + Send + Sync>",
        "Box<dyn Fn()>"
    ));
    assert!(!relaxed_argument("Box<dyn Fn()>", "Box<dyn Fn() + Send>"));
    assert!(!relaxed_argument("Box<dyn Fn() + Send>", "Box<dyn Gn()>"));
}

/// A `'static` reference argument that became a reference of any lifetime takes every value it
/// took, and the other way round refuses the references that do not live forever.
#[test]
fn a_static_reference_argument_made_any_lifetime_is_relaxed() {
    assert!(relaxed_argument("&'static str", "&'a str"));
    assert!(relaxed_argument("&'static str", "&str"));
    assert!(!relaxed_argument("&'a str", "&'static str"));
}

/// A lifetime made `'static` is narrowed, and any other lifetime change is not.
#[test]
fn only_a_lifetime_made_static_becomes_static() {
    assert!(becomes_static("&'a str", "&'static str"));
    assert!(becomes_static("&str", "&'static str"));
    assert!(becomes_static("Ref<'a, u8>", "Ref<'static, u8>"));
    assert!(!becomes_static("&'static str", "&'a str"));
    assert!(!becomes_static("&'a str", "&'b str"));
    assert!(!becomes_static("&'a str", "&'a str"));
    assert!(!becomes_static("&'a str", "&'static String"));
}

/// Only `Send` and `Sync` count as the auto traits a type may gain.
#[test]
fn only_send_and_sync_are_gained_auto_traits() {
    assert!(gained_auto_traits(
        "Box<dyn Speak>",
        "Box<dyn Speak + Send>"
    ));
    assert!(!gained_auto_traits(
        "Box<dyn Speak>",
        "Box<dyn Speak + Clone>"
    ));
    assert!(!gained_auto_traits("Box<dyn Speak>", "Box<dyn Speak>"));
}

/// A public struct `S` with the given type parameters.
fn container(names: &[&str]) -> Symbol {
    of_kind(
        "struct",
        &[],
        None,
        names.iter().map(|n| generic(n, &[])).collect(),
    )
}

#[test]
fn a_member_type_follows_a_type_parameter_renamed_in_place() {
    let (old, new) = (container(&["T"]), container(&["U"]));
    assert!(same_member_type(Some(&old), Some(&new), "T", "U"));
    assert!(same_member_type(Some(&old), Some(&new), "Vec<T>", "Vec<U>"));
}

#[test]
fn a_member_type_that_really_changed_is_not_the_same_after_a_rename() {
    let (old, new) = (container(&["T"]), container(&["U"]));
    assert!(!same_member_type(Some(&old), Some(&new), "T", "u32"));
    assert!(!same_member_type(Some(&old), Some(&new), "T", "Vec<U>"));
    let same = container(&["T"]);
    assert!(!same_member_type(Some(&same), Some(&same), "T", "u32"));
    assert!(!same_member_type(None, None, "T", "U"));
}

#[test]
fn swapping_two_parameters_in_a_member_is_not_a_rename() {
    let pair = container(&["A", "B"]);
    assert!(!same_member_type(
        Some(&pair),
        Some(&pair),
        "(A, B)",
        "(B, A)"
    ));
}

#[test]
fn a_dropped_parameter_named_by_the_old_type_is_found() {
    let (old, new) = (container(&["T"]), container(&[]));
    assert!(names_dropped_parameter(&old, &new, "Vec<T>"));
    assert!(!names_dropped_parameter(&old, &new, "Vec<u32>"));
    assert!(!names_dropped_parameter(&old, &new, "Tuple"));
}

#[test]
fn a_renamed_or_kept_parameter_is_not_a_dropped_one() {
    let (old, renamed) = (container(&["T"]), container(&["U"]));
    assert!(!names_dropped_parameter(&old, &renamed, "Vec<T>"));
    assert!(!names_dropped_parameter(&old, &old, "Vec<T>"));
}

/// A box of a trait object is `'static` when no bound is written, so spelling the bound out is the
/// same type.
#[test]
fn a_boxed_trait_object_with_a_written_static_bound_is_the_same() {
    let (old, new) = (function(&[], None, vec![]), function(&[], None, vec![]));
    assert!(same_written(
        &old,
        &new,
        "Box<dyn Fn()>",
        "Box<dyn Fn() + 'static>"
    ));
    assert!(same_written(
        &old,
        &new,
        "Option<Arc<dyn Fn(u8) -> u8 + Send>>",
        "Option<Arc<dyn Fn(u8) -> u8 + Send + 'static>>"
    ));
}

/// A `'static` bound that is not on an owned trait object still means something, and so does a
/// trait object that is not the same one.
#[test]
fn a_static_bound_that_is_not_the_default_is_not_the_same() {
    let (old, new) = (function(&[], None, vec![]), function(&[], None, vec![]));
    assert!(!same_written(
        &old,
        &new,
        "&dyn Fn()",
        "&dyn Fn() + 'static"
    ));
    assert!(!same_written(
        &old,
        &new,
        "Box<dyn Fn()>",
        "Box<dyn Fn(u8) + 'static>"
    ));
}

/// `Self` reads as the name of the type that owns the symbol.
#[test]
fn self_reads_as_the_name_of_the_owning_type() {
    let owned = function(&[], None, vec![]);
    let owner = Symbol::new(
        SymbolRow {
            id: 2,
            qualified: "pkg::f".into(),
            name: "f".into(),
            kind: None,
            source_kind: "function".into(),
            visibility: Some("public".into()),
            internal: false,
            deprecated: false,
            parent_id: None,
            parent_name: Some("pkg::Ctor".into()),
            value: None,
            type_text: None,
            file: None,
            line: None,
        },
        None,
        false,
        Vec::new(),
    );
    assert_eq!(owner_named(&owner, "Option<Self>"), "Option<Ctor>");
    assert_eq!(owner_named(&owner, "Selfish"), "Selfish");
    assert_eq!(owner_named(&owned, "Self"), "Self");
}

/// A reference to the owner written as `Self` is the same type as the one that names the owner.
#[test]
fn a_parameter_that_names_its_owner_as_self_is_the_same() {
    let owned = Symbol::new(
        SymbolRow {
            id: 2,
            qualified: "pkg::SelfP::same".into(),
            name: "same".into(),
            kind: None,
            source_kind: "method".into(),
            visibility: Some("public".into()),
            internal: false,
            deprecated: false,
            parent_id: None,
            parent_name: Some("pkg::SelfP".into()),
            value: None,
            type_text: None,
            file: None,
            line: None,
        },
        None,
        false,
        Vec::new(),
    );
    assert!(same_with_owner(&owned, &owned, "&SelfP", "&Self"));
    assert!(!same_with_owner(&owned, &owned, "&SelfP", "&Other"));
    assert!(!same_with_owner(&owned, &owned, "&SelfQ", "&Self"));
}

/// The written `'static` of a reference in a constant is the default, so it is the same type.
#[test]
fn a_static_reference_is_the_same_as_the_elided_one_in_a_member() {
    assert!(same_member_type(None, None, "&str", "&'static str"));
    assert!(same_member_type(None, None, "&'static str", "&str"));
    assert!(same_member_type(
        None,
        None,
        "Option<&str>",
        "Option<&'static str>"
    ));
    assert!(!same_member_type(None, None, "&str", "&'static [u8]"));
    assert!(!same_member_type(None, None, "&'a str", "&str"));
}

#[test]
fn only_a_concrete_type_is_generalized_to_an_impl_bound() {
    let function = Symbol::new(
        SymbolRow {
            id: 1,
            qualified: "pkg::it".into(),
            name: "it".into(),
            kind: None,
            source_kind: "function".into(),
            visibility: Some("public".into()),
            internal: false,
            deprecated: false,
            parent_id: None,
            parent_name: None,
            value: None,
            type_text: None,
            file: None,
            line: None,
        },
        None,
        false,
        Vec::new(),
    );
    let generalized = |before, after| generalized_to_impl(&function, before, after);
    assert!(generalized("Vec<i32>", "impl IntoIterator<Item = i32>"));
    assert!(generalized("u8", "impl Display"));
    assert!(!generalized("Vec<i32>", "impl IntoIterator<Item = String>"));
    assert!(!generalized("impl IntoIterator<Item = i32>", "Vec<i32>"));
    assert!(!generalized("impl Display", "impl Debug"));
    assert!(!generalized(
        "Vec<i32>",
        "impl IntoIterator<Item = String> + Send"
    ));
    assert!(generalized(
        "Box<dyn Iterator<Item = i32>>",
        "impl Iterator<Item = i32>"
    ));
    assert!(generalized("&Vec<i32>", "impl IntoIterator<Item = &i32>"));
    assert!(generalized(
        "Vec<(u8, u8)>",
        "impl IntoIterator<Item = (u8, u8)>"
    ));
}
