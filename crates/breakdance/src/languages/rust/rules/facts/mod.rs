//! The facts only the Rust rules read: type paths as rustdoc writes them, and the words a finding
//! uses for a value that changed. Everything else comes from the shared rules core.

mod constant_value;
mod discriminant_value;
mod discriminants;
mod equivalence;
mod extension;
mod target_features;
mod transition;
mod type_params;
mod written_type;

pub(crate) use constant_value::same_value;
pub use discriminant_value::DiscriminantValue;
pub use discriminants::Discriminants;
pub(crate) use equivalence::{
    becomes_static, gained_auto_traits, generalized_to_impl, implementable,
    names_dropped_parameter, relaxed_argument, same_member_type, same_with_owner, same_written,
    widened_argument,
};
pub use extension::Extension;
pub use target_features::TargetFeatures;
pub use transition::Transition;
pub(crate) use type_params::{added_for_impl_args, lifetimes_dropped, loosened};
pub use written_type::WrittenType;
