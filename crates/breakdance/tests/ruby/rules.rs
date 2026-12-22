//! Breaking-change rule tests for the Ruby adapter, one module per rule file, through the public
//! rules API.

mod class_superclass_changed;
mod constant_value_changed;
mod fixtures;
mod internal_marked;
mod member_static_added;
mod method_now_abstract;
mod mixin_removed;
mod named_parameter_renamed;
mod object_declaration_removed;
mod object_kind_changed;
mod object_visibility_narrowed;
mod parameter_declaration_removed;
mod parameter_default_changed;
mod parameter_kind_changed;
mod parameter_required_added;
mod parameter_required_changed;
mod parameter_type_changed;
mod property_readonly_added;
mod property_type_changed;
mod return_type_changed;
mod run;

use breakdance::languages::ruby::rules::rules;

#[test]
fn ruby_runs_each_rule_once_with_a_unique_id() {
    let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len());
    assert_eq!(
        ids.iter()
            .filter(|id| **id == "OBJECT_DECLARATION_REMOVED")
            .count(),
        1
    );
}
