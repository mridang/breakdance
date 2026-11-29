//! The conversion context: the names in the dump and the type parameters in scope.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(crate) struct Ctx {
    /// Qualified names of every type in the dump.
    pub(crate) types: BTreeSet<String>,
    /// Root namespace of the analysed package; qualified names under it are Internal.
    pub(crate) package: String,
    /// Type parameter names declared by each type in the dump, keyed by qualified name.
    pub(crate) decl: BTreeMap<String, Vec<String>>,
    /// Type parameter names in scope at the current position.
    pub(crate) vars: Vec<String>,
}
