//! The Rust breakage rule set: the facts of both snapshots, the type relations they are graded
//! with, and one file per concept of comparison.

mod constant_value_changed;
mod copy_impl_added;
mod derive_trait_impl_removed;
mod enum_marked_non_exhaustive;
mod enum_no_longer_non_exhaustive;
mod enum_variant_added;
mod enum_variant_marked_deprecated;
mod exhaustive_enum_added;
mod exhaustive_struct_added;
mod exhaustive_struct_with_private_fields_added;
mod function_added;
mod function_changed_abi;
mod function_marked_deprecated;
mod function_no_longer_unsafe;
mod function_unsafe_added;
mod helpers;
mod parameter_added_required;
mod parameter_changed_type;
mod parameter_removed;
mod return_changed_type;
mod supertrait_removed;
mod table_1;
mod table_2;
mod table_3;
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

use crate::ir::rule::Rule;

pub(crate) use constant_value_changed::*;
pub(crate) use copy_impl_added::*;
pub(crate) use derive_trait_impl_removed::*;
pub(crate) use enum_marked_non_exhaustive::*;
pub(crate) use enum_no_longer_non_exhaustive::*;
pub(crate) use enum_variant_added::*;
pub(crate) use enum_variant_marked_deprecated::*;
pub(crate) use exhaustive_enum_added::*;
pub(crate) use exhaustive_struct_added::*;
pub(crate) use exhaustive_struct_with_private_fields_added::*;
pub(crate) use function_added::*;
pub(crate) use function_changed_abi::*;
pub(crate) use function_marked_deprecated::*;
pub(crate) use function_no_longer_unsafe::*;
pub(crate) use function_unsafe_added::*;
pub(crate) use helpers::*;
pub(crate) use parameter_added_required::*;
pub(crate) use parameter_changed_type::*;
pub(crate) use parameter_removed::*;
pub(crate) use return_changed_type::*;
pub(crate) use supertrait_removed::*;
pub(crate) use trait_added_supertrait::*;
pub(crate) use trait_associated_const_added::*;
pub(crate) use trait_marked_deprecated::*;
pub(crate) use trait_method_added::*;
pub(crate) use trait_newly_sealed::*;
pub(crate) use trait_no_longer_dyn_compatible::*;
pub(crate) use type_changed::*;
pub(crate) use type_kind_changed::*;
pub(crate) use type_marked_deprecated::*;
pub(crate) use unconditionally_sealed_trait_became_unsealed::*;
pub(crate) use union_added::*;
pub(crate) use visibility_narrowed::*;

pub use helpers::attribute_query;
pub use helpers::modifier_query;
pub use helpers::relation_query;

/// The Rust breakage rules, in the order cargo-semver-checks lists them: Major first.
pub fn rules() -> Vec<Box<dyn Rule>> {
    let mut rules = table_1::first_rules();
    rules.extend(table_2::second_rules());
    rules.extend(table_3::third_rules());
    rules
}
