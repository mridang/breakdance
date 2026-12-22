//! The facts only the Rust rules read: type paths as rustdoc writes them, and the words a finding
//! uses for a value that changed. Everything else comes from the shared rules core.

mod discriminant_value;
mod discriminants;
mod equivalence;
mod extension;
mod target_features;
mod transition;
mod type_params;
mod written_type;

pub use discriminant_value::DiscriminantValue;
pub use discriminants::Discriminants;
pub(crate) use equivalence::{
    becomes_static, gained_auto_traits, implementable, relaxed_argument, same_under_defaults,
    same_written, widened_argument,
};
pub use extension::Extension;
pub use target_features::TargetFeatures;
pub use transition::Transition;
pub(crate) use type_params::{added_for_impl_args, lifetimes_dropped, loosened};
pub use written_type::WrittenType;
