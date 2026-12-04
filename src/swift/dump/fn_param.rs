//! One parameter of a callable signature.

use super::frag::Frag;

/// One parameter of a callable signature.
#[derive(Clone, Default)]
pub(crate) struct FnParam {
    /// The declaration tokens of the parameter.
    pub(crate) decl: Vec<Frag>,
}
