//! One generic parameter: its name, its position and the depth of the scope that declares it.

/// One generic parameter: its name, its position and the depth of the scope that declares it.
#[derive(Clone)]
pub(crate) struct GParam {
    /// The parameter name, such as `T`.
    pub(crate) name: String,
    /// The position of the parameter among its siblings.
    pub(crate) index: u64,
    /// The depth of the scope that declares the parameter.
    pub(crate) depth: u64,
}
