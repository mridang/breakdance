//! One type parameter of a generic symbol, as the comparison rules read it.

/// A type parameter of a generic symbol: its name and the written text of its bounds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeParam {
    name: String,
    bounds: Vec<String>,
}

impl TypeParam {
    /// Creates a type parameter from its name and its bounds in position order.
    pub(crate) fn new(name: String, bounds: Vec<String>) -> Self {
        Self { name, bounds }
    }

    /// The name of the type parameter.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The written text of each bound, in position order.
    pub(crate) fn bounds(&self) -> &[String] {
        &self.bounds
    }

    /// Whether this parameter has a bound that `before` did not have.
    pub(crate) fn gained_bound_over(&self, before: &TypeParam) -> bool {
        self.bounds
            .iter()
            .any(|bound| !before.bounds.contains(bound))
    }
}

#[cfg(test)]
#[path = "type_param.test.rs"]
mod tests;
