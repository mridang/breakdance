//! Rust breakage rule table, part 3 of 3: the lints in cargo-semver-checks order.

use super::*;
use crate::ir::rule::{Rule, Severity};

/// The Rust breakage rules three of the 10 in cargo-semver-checks order.
pub(crate) fn third_rules() -> Vec<Box<dyn Rule>> {
    vec![
        breakage(
            "FUNCTION_ADDED",
            Severity::Review,
            "public function {symbol} was added",
            function_added,
        ),
        breakage(
            "UNION_ADDED",
            Severity::Review,
            "public union {symbol} was added",
            union_added,
        ),
        breakage(
            "TYPE_MARKED_DEPRECATED",
            Severity::Review,
            "public type {symbol} was marked deprecated",
            type_marked_deprecated,
        ),
        breakage(
            "TRAIT_MARKED_DEPRECATED",
            Severity::Review,
            "public trait {symbol} was marked deprecated",
            trait_marked_deprecated,
        ),
        breakage(
            "FUNCTION_MARKED_DEPRECATED",
            Severity::Review,
            "public function {symbol} was marked deprecated",
            function_marked_deprecated,
        ),
        breakage(
            "ENUM_VARIANT_MARKED_DEPRECATED",
            Severity::Review,
            "public enum variant {symbol} was marked deprecated",
            enum_variant_marked_deprecated,
        ),
        breakage(
            "ENUM_NO_LONGER_NON_EXHAUSTIVE",
            Severity::Review,
            "public enum {symbol} is no longer non_exhaustive",
            enum_no_longer_non_exhaustive,
        ),
        breakage(
            "FUNCTION_NO_LONGER_UNSAFE",
            Severity::Review,
            "public function {symbol} is no longer unsafe",
            function_no_longer_unsafe,
        ),
        breakage(
            "UNCONDITIONALLY_SEALED_TRAIT_BECAME_UNSEALED",
            Severity::Review,
            "public trait {symbol} lost sealing supertrait {detail}",
            unconditionally_sealed_trait_became_unsealed,
        ),
        breakage(
            "CONSTANT_VALUE_CHANGED",
            Severity::Review,
            "public {symbol} changed value: {detail}",
            constant_value_changed,
        ),
    ]
}
