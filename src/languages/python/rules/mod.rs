//! The Python breakage rules: Griffe's breakage kinds (`griffe/_internal/diff.py`) read from the
//! IR. Each rule keeps the id, severity and breaking set of `src/ir/rules/breaking/python.txt`.
//! The two attribute kinds of the Cozo rules (ATTRIBUTE_CHANGED_TYPE, ATTRIBUTE_CHANGED_VALUE)
//! are not here: Griffe never yields them and `Severity` has no non-breaking level to report them
//! at.

/// The class base rule.
pub mod bases;
/// The MEMBER_BECAME_INSTANCE rule.
pub mod became_instance;
mod container;
/// The MEMBER_ADDED_TO_IMPLEMENTABLE rule.
pub mod implementable;
/// The OBJECT_CHANGED_KIND rule.
pub mod kind;
/// The PARAMETER_* rules.
pub mod params;
/// The OBJECT_REMOVED rule.
pub mod removed;
/// The RETURN_CHANGED_TYPE rule.
pub mod returns;
/// The MEMBER_BECAME_STATIC rule.
pub mod scope;
mod view;

use crate::ir::rule::Rule;

/// The Python rules, in the order `breaking.txt` lists them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(removed::ObjectRemoved),
        Box::new(kind::ObjectChangedKind),
        Box::new(bases::ClassRemovedBase),
        Box::new(params::ParameterRemoved),
        Box::new(params::ParameterMoved),
        Box::new(params::ParameterChangedKind),
        Box::new(params::ParameterChangedRequired),
        Box::new(params::ParameterChangedDefault),
        Box::new(params::ParameterAddedRequired),
        Box::new(params::ParameterChangedType),
        Box::new(returns::ReturnChangedType),
        Box::new(scope::MemberBecameStatic),
        Box::new(became_instance::MemberBecameInstance),
        Box::new(implementable::MemberAddedToImplementable),
    ]
}
