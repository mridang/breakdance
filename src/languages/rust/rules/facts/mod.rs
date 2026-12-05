//! The facts only the Rust rules read: type paths as rustdoc writes them, and the words a finding
//! uses for a value that changed. Everything else comes from the shared rules core.

mod discriminants;
mod transition;
mod written_type;

pub use discriminants::Discriminants;
pub use transition::Transition;
pub use written_type::WrittenType;
