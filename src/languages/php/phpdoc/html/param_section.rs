//! One argument element of a signature, read into a typed parameter.

use super::element::Element;
use super::type_text::TypeText;
use crate::languages::php::input::Parameter;

/// One `phpdocumentor-signature__argument` element.
pub(crate) struct ParamSection<'a>(Element<'a>);

impl<'a> ParamSection<'a> {
    const NAME: &'static str = ".phpdocumentor-signature__argument__name";
    const TYPE: &'static str = ".phpdocumentor-signature__argument__type";

    pub(crate) fn new(element: Element<'a>) -> Self {
        Self(element)
    }

    /// The parameter at `position`. A parameter is optional when its text has a `[`, or when it
    /// has a default; variadic when it has `...`; by reference when it has `&`. The default is the
    /// text after the first `=`, without a closing `]`.
    pub(crate) fn parameter(&self, position: u64) -> Parameter {
        let full = self.0.text();
        let name = self
            .0
            .first(Self::NAME)
            .map(|n| n.text())
            .unwrap_or_default()
            .trim_start_matches('$')
            .to_string();
        let ty = self.0.first(Self::TYPE).and_then(|t| TypeText::new(t).ty());
        let default = self
            .0
            .raw_text()
            .split_once('=')
            .map(|(_, d)| d.trim().trim_end_matches(']').trim().to_string())
            .filter(|d| !d.is_empty());
        Parameter {
            name,
            position: Some(position),
            ty,
            optional: full.contains('[') || default.is_some(),
            variadic: full.contains("..."),
            by_ref: full.contains('&'),
            default,
        }
    }
}
