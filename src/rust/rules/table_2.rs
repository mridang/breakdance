//! Rust breakage rule table, part 2 of 3: the lints in cargo-semver-checks order.

use super::*;
use crate::ir::rule::{Rule, Severity};

/// The Rust breakage rules two of the 11 in cargo-semver-checks order.
pub(crate) fn second_rules() -> Vec<Box<dyn Rule>> {
    vec![
        breakage(
            "PARAMETER_CHANGED_TYPE",
            Severity::Breaking,
            "public {symbol} changed parameter {detail}",
            parameter_changed_type,
        ),
        breakage(
            "RETURN_CHANGED_TYPE",
            Severity::Breaking,
            "public {symbol} changed result type: {detail}",
            return_changed_type,
        ),
        breakage(
            "ENUM_VARIANT_ADDED",
            Severity::Breaking,
            "public enum {symbol} gained variant {detail}",
            enum_variant_added,
        ),
        breakage(
            "ENUM_MARKED_NON_EXHAUSTIVE",
            Severity::Breaking,
            "public enum {symbol} was marked non_exhaustive",
            enum_marked_non_exhaustive,
        ),
        breakage(
            "FUNCTION_UNSAFE_ADDED",
            Severity::Breaking,
            "public function {symbol} became unsafe",
            function_unsafe_added,
        ),
        breakage(
            "FUNCTION_CHANGED_ABI",
            Severity::Breaking,
            "public function {symbol} changed ABI: {detail}",
            function_changed_abi,
        ),
        breakage(
            "DERIVE_TRAIT_IMPL_REMOVED",
            Severity::Breaking,
            "public type {symbol} no longer implements derived trait {detail}",
            derive_trait_impl_removed,
        ),
        breakage(
            "COPY_IMPL_ADDED",
            Severity::Breaking,
            "public type {symbol} now implements Copy: {detail}",
            copy_impl_added,
        ),
        breakage(
            "EXHAUSTIVE_STRUCT_ADDED",
            Severity::Review,
            "public struct {symbol} was added without private fields or non_exhaustive",
            exhaustive_struct_added,
        ),
        breakage(
            "EXHAUSTIVE_STRUCT_WITH_PRIVATE_FIELDS_ADDED",
            Severity::Review,
            "public struct {symbol} was added with private fields and without non_exhaustive",
            exhaustive_struct_with_private_fields_added,
        ),
        breakage(
            "EXHAUSTIVE_ENUM_ADDED",
            Severity::Review,
            "public enum {symbol} was added without non_exhaustive",
            exhaustive_enum_added,
        ),
    ]
}
