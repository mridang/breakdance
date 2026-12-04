//! The conversion context that carries the module path, known types and type parameters through a
//! dump.

use crate::languages::go::dump::NamedSpec;
use std::collections::BTreeSet;

/// Carries the module path, the known type names and the type parameters in scope during
/// conversion.
pub struct ConvertContext<'a> {
    pub module: &'a str,
    pub known: &'a BTreeSet<String>,
    pub tparams: Vec<String>,
}

impl ConvertContext<'_> {
    /// Returns a copy of this context with the given type parameter names in scope.
    pub fn with_tparams(&self, names: Vec<String>) -> ConvertContext<'_> {
        ConvertContext {
            module: self.module,
            known: self.known,
            tparams: names,
        }
    }
}

/// Returns the names of the given type parameters, in declaration order.
pub fn tparam_names(params: &[NamedSpec]) -> Vec<String> {
    params.iter().map(|p| p.name.clone()).collect()
}
