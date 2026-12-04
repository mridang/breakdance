//! The parameter list of a signature: its argument elements, read in declaration order.

use super::element::Element;
use super::param_section::ParamSection;
use crate::languages::php::input::Parameter;

/// The argument elements of one signature block.
pub(crate) struct ParamList<'a>(Option<Element<'a>>);

impl<'a> ParamList<'a> {
    const ARGUMENT: &'static str = ".phpdocumentor-signature__argument";

    pub(crate) fn new(signature: Option<Element<'a>>) -> Self {
        Self(signature)
    }

    /// The parameters in declaration order; a signature without arguments has none.
    pub(crate) fn params(&self) -> Vec<Parameter> {
        let Some(signature) = self.0 else {
            return vec![];
        };
        signature
            .all(Self::ARGUMENT)
            .into_iter()
            .enumerate()
            .map(|(i, arg)| ParamSection::new(arg).parameter(i as u64))
            .collect()
    }
}
