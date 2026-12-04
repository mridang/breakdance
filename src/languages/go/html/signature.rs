//! A function signature, read from the text that starts at its parameter list.

use super::code::Code;
use super::context::Context;
use super::params::ParamList;
use crate::languages::go::dump::{NamedSpec, SignatureSpec};

/// The text of one signature, with the type parameters it declares and the names in scope.
pub struct Signature<'a> {
    pub text: &'a str,
    pub type_params: Vec<NamedSpec>,
    pub scope: &'a [String],
    pub ctx: &'a Context<'a>,
}

impl Signature<'_> {
    /// The parameters and results of the signature, or none when the parameter list never closes.
    pub fn spec(self) -> Option<SignatureSpec> {
        let s = self.text.trim();
        let close = Code(s).matching('(', ')')?;
        let (mut params, variadic) = ParamList(&s[1..close]).parse();
        self.ctx.qualify_params(&mut params, self.scope);
        let res = s[close + 1..].trim();
        let mut results = if res.is_empty() {
            vec![]
        } else if res.starts_with('(') {
            ParamList(&res[1..Code(res).matching('(', ')')?]).parse().0
        } else {
            vec![NamedSpec {
                name: String::new(),
                ty: res.to_string(),
            }]
        };
        self.ctx.qualify_params(&mut results, self.scope);
        Some(SignatureSpec {
            type_params: self.type_params,
            params,
            results,
            variadic,
        })
    }
}
