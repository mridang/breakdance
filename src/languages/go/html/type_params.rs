//! The type parameter list of a generic function or type declaration.

use super::context::Context;
use super::params::ParamList;
use crate::languages::go::dump::NamedSpec;

/// The text between the square brackets of a type parameter list.
pub struct TypeParams<'a>(pub &'a str);

impl TypeParams<'_> {
    /// The type parameters in order, with their constraints qualified against the parameters that
    /// the list declares.
    pub fn decls(&self, ctx: &Context<'_>) -> Vec<NamedSpec> {
        let (mut tps, _) = ParamList(self.0).parse();
        let scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
        ctx.qualify_params(&mut tps, &scope);
        tps
    }
}
