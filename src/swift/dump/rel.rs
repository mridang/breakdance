//! One relationship between two symbols of a graph.

/// A relationship: the source symbol, the target, and the kind that links them.
#[derive(Clone)]
pub(crate) struct Rel {
    /// The relationship kind, such as `memberOf` or `conformsTo`.
    pub(crate) kind: String,
    /// The USR of the symbol the relationship starts from.
    pub(crate) source: String,
    /// The USR of the symbol it points to.
    pub(crate) target: String,
    /// The name to use when the target is not in the input.
    pub(crate) fallback: Option<String>,
}
