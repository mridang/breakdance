//! Rule-level Rust tests: each rule run on pairs of snapshots through the public rule set.

mod constant_value_changed;
mod copy_impl_added;
mod derive_trait_impl_removed;
mod enum_marked_non_exhaustive;
mod enum_no_longer_non_exhaustive;
mod enum_variant_added;
mod enum_variant_marked_deprecated;
mod exhaustive_enum_added;
mod exhaustive_struct_added;
mod function_added;
mod function_changed_abi;
mod function_marked_deprecated;
mod function_no_longer_unsafe;
mod function_unsafe_added;
mod modifier_query;
mod parameter_added_required;
mod parameter_changed_type;
mod parameter_removed;
mod return_changed_type;
mod supertrait_removed;
mod trait_added_supertrait;
mod trait_associated_const_added;
mod trait_marked_deprecated;
mod trait_method_added;
mod trait_newly_sealed;
mod trait_no_longer_dyn_compatible;
mod type_changed;
mod type_kind_changed;
mod type_marked_deprecated;
mod unconditionally_sealed_trait_became_unsealed;
mod union_added;
mod visibility_narrowed;

use crate::common::*;
use serde_json::json;
use super_ast::ir::rule::Severity;
use super_ast::languages::rust::rules::rules;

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
    assert!(run("EXHAUSTIVE_STRUCT_ADDED", &old, &new).is_empty());
    let found = run("EXHAUSTIVE_STRUCT_WITH_PRIVATE_FIELDS_ADDED", &old, &new);
    assert_one(
        &found,
        "EXHAUSTIVE_STRUCT_WITH_PRIVATE_FIELDS_ADDED",
        "sample_api::shapes::Extra",
        Severity::Review,
    );
}
