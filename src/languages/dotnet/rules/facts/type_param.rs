//! One type parameter of a generic symbol, with its bounds in position order.

/// One type parameter of a generic symbol.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TypeParam {
    /// The parameter name.
    pub(crate) name: String,
    /// The written bounds, in position order.
    pub(crate) bounds: Vec<String>,
}

impl TypeParam {
    /// Whether this parameter has a bound that the before-parameter did not have.
    pub(crate) fn gained_bound_over(&self, before: &TypeParam) -> bool {
        self.bounds
            .iter()
            .any(|bound| !before.bounds.contains(bound))
    }
}
