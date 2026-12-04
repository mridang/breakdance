//! The generic parameters and the constraints a symbol declares.

use super::g_constraint::GConstraint;
use super::g_param::GParam;

/// The generic parameters and the constraints a symbol declares.
#[derive(Clone, Default)]
pub(crate) struct Generics {
    /// The generic parameters the symbol declares.
    pub(crate) parameters: Vec<GParam>,
    /// The constraints written on them.
    pub(crate) constraints: Vec<GConstraint>,
}
