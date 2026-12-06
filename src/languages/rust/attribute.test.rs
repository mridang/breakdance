//! Unit tests for `attribute`, kept beside the code they check.

use super::*;

/// The name of an attribute written as the source page writes it, without `#[` and `]`.
#[test]
fn the_name_is_read_without_an_unsafe_wrapper() {
    assert_eq!(Attribute::of("unsafe(no_mangle)").name(), "no_mangle");
}

/// A bare attribute has its own text as its name.
#[test]
fn a_bare_attribute_is_its_own_name() {
    assert_eq!(Attribute::of("must_use").name(), "must_use");
}

/// The value of an export name is read without its quotes, through the unsafe wrapper.
#[test]
fn an_export_name_value_is_read_without_quotes() {
    let attribute = Attribute::of("unsafe(export_name = \"exported_f\")");
    assert_eq!(attribute.name(), "export_name");
    assert_eq!(attribute.value().as_deref(), Some("exported_f"));
}

/// Each `enable` argument of a target feature attribute is a feature.
#[test]
fn every_enabled_feature_is_listed() {
    let attribute = Attribute::of("target_feature(enable = \"avx2\", enable = \"fma\")");
    assert_eq!(attribute.features(), ["avx2", "fma"]);
}

/// Another attribute enables no feature.
#[test]
fn another_attribute_enables_no_feature() {
    assert!(Attribute::of("inline").features().is_empty());
}

/// The helper attributes of a derive are the names inside `attributes(...)`.
#[test]
fn a_derive_lists_its_helper_attributes() {
    let attribute = Attribute::of("proc_macro_derive(MyDerive, attributes(helper, other))");
    assert_eq!(attribute.helpers(), ["helper", "other"]);
}

/// A derive without helper attributes has none.
#[test]
fn a_derive_without_helpers_has_none() {
    assert!(
        Attribute::of("proc_macro_derive(MyDerive)")
            .helpers()
            .is_empty()
    );
}

/// The arguments of `repr` are split at their commas.
#[test]
fn repr_arguments_are_listed() {
    let attribute = Attribute::of("repr(C, align(8))");
    assert_eq!(attribute.arguments(), ["C", "align(8)"]);
}
