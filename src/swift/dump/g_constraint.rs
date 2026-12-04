//! One generic constraint, such as `T: Hashable` or `T == U`.

/// One generic constraint, such as `T: Hashable` or `T == U`.
#[derive(Clone)]
pub(crate) struct GConstraint {
    /// The constraint kind: `conformance`, `superclass` or `sameType`.
    pub(crate) kind: String,
    /// The constrained name.
    pub(crate) lhs: String,
    /// The bound or the type it must equal.
    pub(crate) rhs: String,
}
