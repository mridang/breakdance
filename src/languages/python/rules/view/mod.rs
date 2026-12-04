//! The Python view of one comparison, read by every Python rule. Griffe's diff compares the two
//! The view of one comparison, read by every Python rule: the two sides, their containers and their
//! members.

mod comparison;
mod finding;
mod methods;
mod side;

pub use comparison::Comparison;
pub use finding::finding;
