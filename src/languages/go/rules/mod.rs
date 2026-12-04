//! The Go breaking-change rule set, listed in the order the apidiff rules are reported.

mod breakage;
mod hit;
mod interfaces;
mod kinds;
mod params;
mod public;
pub mod query;
mod side;
mod symbol;
mod types;

use crate::ir::rule::Rule;
use breakage::Breakage;
use interfaces::{interface_method_added, interface_no_longer_implements};
use kinds::{constant_value_changed, object_changed_kind, object_removed};
use params::{parameter_added_required, parameter_changed_type, parameter_removed};
use types::{return_changed_type, type_changed};

/// Returns the Go breaking-change rules, in the order they are checked.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(Breakage {
            id: "OBJECT_REMOVED",
            message: "public {kind} {symbol} was removed",
            compare: object_removed,
        }),
        Box::new(Breakage {
            id: "OBJECT_CHANGED_KIND",
            message: "public {symbol} changed kind: {detail}",
            compare: object_changed_kind,
        }),
        Box::new(Breakage {
            id: "TYPE_CHANGED",
            message: "public {symbol} changed type: {detail}",
            compare: type_changed,
        }),
        Box::new(Breakage {
            id: "CONSTANT_VALUE_CHANGED",
            message: "public {symbol} changed value: {detail}",
            compare: constant_value_changed,
        }),
        Box::new(Breakage {
            id: "PARAMETER_CHANGED_TYPE",
            message: "public {symbol} changed parameter {detail}",
            compare: parameter_changed_type,
        }),
        Box::new(Breakage {
            id: "PARAMETER_REMOVED",
            message: "public {symbol} removed parameter {detail}",
            compare: parameter_removed,
        }),
        Box::new(Breakage {
            id: "PARAMETER_ADDED_REQUIRED",
            message: "public {symbol} added required parameter {detail}",
            compare: parameter_added_required,
        }),
        Box::new(Breakage {
            id: "RETURN_CHANGED_TYPE",
            message: "public {symbol} changed result type: {detail}",
            compare: return_changed_type,
        }),
        Box::new(Breakage {
            id: "INTERFACE_NO_LONGER_IMPLEMENTS",
            message: "public {symbol} no longer implements {detail}",
            compare: interface_no_longer_implements,
        }),
        Box::new(Breakage {
            id: "INTERFACE_METHOD_ADDED",
            message: "public {symbol} gained method {detail}",
            compare: interface_method_added,
        }),
    ]
}
