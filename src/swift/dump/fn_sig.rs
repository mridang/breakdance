//! The signature of a callable: its parameters and its return tokens.

use super::fn_param::FnParam;
use super::frag::Frag;

/// The signature of a callable: its parameters and its return tokens.
#[derive(Clone, Default)]
pub(crate) struct FnSig {
    /// The parameters in declaration order.
    pub(crate) parameters: Vec<FnParam>,
    /// The tokens of the return type.
    pub(crate) returns: Vec<Frag>,
}
