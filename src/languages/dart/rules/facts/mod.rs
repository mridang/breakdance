//! The fact classes the Dart rules read: both snapshots, their symbols and parameters, the class
//! hierarchy, and the grading of a written type change.

mod facts;
mod hier;
mod hit;
mod param;
mod scope;
mod side;
mod sym;
mod type_change;

pub use facts::Facts;
pub use hit::Hits;
pub use type_change::{TypeChange, TypeText};
