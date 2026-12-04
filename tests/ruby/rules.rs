//! Breaking-change rule tests for the Ruby adapter, one module per rule file, through the public
//! rules API.

mod constant_value;
mod fixtures;
mod member_scope;
mod object_removed;
mod parameter_default;
mod parameter_kind;
mod parameter_removed;
mod parameter_required;
mod parameter_type;
mod property_readonly;
mod property_type;
mod required_parameter;
mod return_type;
mod run;
mod superclass;
mod type_kind;
mod visibility;

use super_ast::languages::ruby::rules::rules;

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
