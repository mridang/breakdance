//! Rule-level Rust tests: each rule run on pairs of snapshots through the public rule set.

mod api_changed;
mod auto_trait_impl_removed;
mod blanket_impl_added;
mod blanket_impl_removed;
mod constant_value_review;
mod derive_helper_removed;
mod enum_discriminant_changed;
mod enum_discriminants_undefined;
mod enum_exhaustive_added;
mod enum_nonexhaustive_added;
mod enum_nonexhaustive_removed;
mod enum_variant_added;
mod enum_variant_field_added;
mod export_name_changed;
mod function_abi_changed;
mod function_declaration_added;
mod function_deprecation_added;
mod function_must_use_added;
mod function_unsafe_added;
mod function_unsafe_removed;
mod generic_parameters_changed;
mod impl_associated_type_changed;
mod inherent_method_receiver_changed;
mod member_type_changed;
mod modifier_query;
mod object_declaration_removed;
mod object_kind_changed;
mod object_visibility_narrowed;
mod parameter_declaration_removed;
mod parameter_required_added;
mod parameter_type_changed;
mod reexport_removed;
mod repr_integer_changed;
mod repr_transparent_removed;
mod return_type_changed;
mod struct_exhaustive_added;
mod struct_field_added;
mod struct_kind_changed;
mod target_feature_added;
mod trait_associated_type_added;
mod trait_associated_type_bounds_changed;
mod trait_constant_added;
mod trait_deprecation_added;
mod trait_dyn_removed;
mod trait_method_added;
mod trait_method_receiver_changed;
mod trait_sealed_added;
mod trait_sealed_removed;
mod trait_supertrait_added;
mod trait_supertrait_removed;
mod tuple_struct_field_added;
mod type_copy_added;
mod type_deprecation_added;
mod type_derive_removed;
mod type_lifetime_params_changed;
mod union_declaration_added;
mod variant_deprecation_added;

use crate::common::*;
use breakdance::ir::rule::Severity;
use breakdance::languages::rust::rules::rules;
use serde_json::json;

#[test]
fn identical_rust_snapshots_give_no_findings_from_any_rule() {
    let snap = sample();
    for rule in rules() {
        assert!(
            run(rule.id(), &snap, &snap).is_empty(),
            "{} fired on identical snapshots",
            rule.id()
        );
    }
}

#[test]
fn a_new_struct_with_private_fields_is_reported_for_review() {
    let old = sample();
    let mut new = old.clone();
    add_like(
        &mut new,
        "sample_api::shapes::Point",
        "sample_api::shapes::Extra",
        "sample_api::shapes",
    );
    symbol_mut(&mut new, "sample_api::shapes::Extra")
        .ext
        .insert("has_stripped_fields".into(), json!(true));
    assert!(run("STRUCT_EXHAUSTIVE_ADDED", &old, &new).is_empty());
    let found = run("STRUCT_OPAQUE_ADDED", &old, &new);
    assert_one(
        &found,
        "STRUCT_OPAQUE_ADDED",
        "sample_api::shapes::Extra",
        Severity::Review,
    );
}

#[test]
fn a_finding_names_the_crate_as_package_and_the_module_path_as_namespace() {
    let mut old = sample();
    symbol_mut(&mut old, "sample_api::MAX").value = Some("1".into());
    let mut new = old.clone();
    symbol_mut(&mut new, "sample_api::MAX").value = Some("2".into());
    let found = run("CONSTANT_VALUE_REVIEW", &old, &new);
    assert_facts(
        &found[0],
        &[("package", "sample_api"), ("namespace", "sample_api")],
    );

    let mut narrowed = sample();
    symbol_mut(&mut narrowed, "sample_api::shapes::Point").visibility =
        breakdance::model::Visibility::Internal;
    let found = run("OBJECT_VISIBILITY_NARROWED", &sample(), &narrowed);
    assert_facts(
        &found[0],
        &[
            ("package", "sample_api"),
            ("namespace", "sample_api::shapes"),
        ],
    );
}
