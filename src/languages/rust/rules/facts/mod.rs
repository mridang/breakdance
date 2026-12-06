//! The facts only the Rust rules read: type paths as rustdoc writes them, and the words a finding
//! uses for a value that changed. Everything else comes from the shared rules core.

mod discriminant_value;
mod discriminants;
mod extension;
mod target_features;
mod transition;
mod written_type;

pub use discriminant_value::DiscriminantValue;
pub use discriminants::Discriminants;
pub use extension::Extension;
pub use target_features::TargetFeatures;
pub use transition::Transition;
pub use written_type::WrittenType;
