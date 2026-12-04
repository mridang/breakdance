//! The facts that only the Dart rules read: which symbols Dart treats as public, the class
//! hierarchy both snapshots span, the grading of a written type change, and how a parameter is
//! passed. Everything else comes from the shared rules core.

pub(crate) mod dart_change;
pub(crate) mod hierarchy;
pub(crate) mod param;
pub(crate) mod type_change;

pub use type_change::TypeText;
