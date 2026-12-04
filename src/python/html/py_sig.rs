//! The signature a Python page entry carries, as the dialect reads it.

use super::parameter::Parameter;

/// A Python object's signature: a callable's parameters and return type, or an attribute's
/// annotation and value. A property keeps its annotation as its return type.
#[derive(Default)]
pub(super) struct PySig {
    pub(super) params: Vec<Parameter>,
    pub(super) returns: Option<String>,
    pub(super) annotation: Option<String>,
    pub(super) value: Option<String>,
}
