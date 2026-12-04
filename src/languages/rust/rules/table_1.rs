//! Rust breakage rule table, part 1 of 3: the lints in cargo-semver-checks order.

use super::*;
use crate::ir::rule::{Rule, Severity};

/// The Rust breakage rules one of the 11 in cargo-semver-checks order.
pub(crate) fn first_rules() -> Vec<Box<dyn Rule>> {
    vec![
        breakage(
            "TRAIT_ADDED_SUPERTRAIT",
            Severity::Breaking,
            "public trait {symbol} gained supertrait {detail}",
            trait_added_supertrait,
        ),
        breakage(
            "TRAIT_NEWLY_SEALED",
            Severity::Breaking,
            "public trait {symbol} became sealed by supertrait {detail}",
            trait_newly_sealed,
        ),
        breakage(
            "TRAIT_NO_LONGER_DYN_COMPATIBLE",
            Severity::Breaking,
            "public trait {symbol} is {detail}",
            trait_no_longer_dyn_compatible,
        ),
        breakage(
            "TRAIT_METHOD_ADDED",
            Severity::Breaking,
            "public trait {symbol} gained required method {detail}",
            trait_method_added,
        ),
        breakage(
            "TRAIT_ASSOCIATED_CONST_ADDED",
            Severity::Breaking,
            "public trait {symbol} gained associated constant {detail} without a default",
            trait_associated_const_added,
        ),
        breakage(
            "TYPE_KIND_CHANGED",
            Severity::Breaking,
            "public type {symbol} changed kind to {detail}",
            type_kind_changed,
        ),
        breakage(
            "VISIBILITY_NARROWED",
            Severity::Breaking,
            "public {symbol} was narrowed to {detail}",
            visibility_narrowed,
        ),
        breakage(
            "SUPERTRAIT_REMOVED",
            Severity::Breaking,
            "public trait {symbol} lost supertrait {detail}",
            supertrait_removed,
        ),
        breakage(
            "TYPE_CHANGED",
            Severity::Breaking,
            "public {symbol} changed type: {detail}",
            type_changed,
        ),
        breakage(
            "PARAMETER_REMOVED",
            Severity::Breaking,
            "public {symbol} lost parameter {detail}",
            parameter_removed,
        ),
        breakage(
            "PARAMETER_ADDED_REQUIRED",
            Severity::Breaking,
            "public {symbol} gained required parameter {detail}",
            parameter_added_required,
        ),
    ]
}
