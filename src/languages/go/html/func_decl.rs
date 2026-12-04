//! A function or method declaration, read into a function spec.

use super::code::Code;
use super::context::Context;
use super::signature::Signature;
use super::type_params::TypeParams;
use crate::base::html::collapse_whitespace;
use crate::languages::go::dump::FuncSpec;
use crate::languages::go::text::recv_tparams;

/// One function or method declaration with its docstring, read against its package.
pub struct FuncDecl<'a> {
    pub text: &'a str,
    pub doc: &'a str,
    pub ctx: &'a Context<'a>,
}

impl FuncDecl<'_> {
    /// The function spec, or none when the text is not a function declaration that parses.
    pub fn spec(&self) -> Option<FuncSpec> {
        let d = collapse_whitespace(self.text);
        let rest = d.strip_prefix("func ")?;
        let (recv_raw, rest) = Self::receiver(rest)?;
        let name = Code(rest).ident_prefix();
        let mut rest = &rest[name.len()..];
        let mut tps = vec![];
        if rest.starts_with('[') {
            let i = Code(rest).matching('[', ']')?;
            tps = TypeParams(&rest[1..i]).decls(self.ctx);
            rest = &rest[i + 1..];
        }
        let mut scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
        let recv_tps = recv_raw.as_deref().and_then(recv_tparams);
        scope.extend(recv_tps.unwrap_or_default());
        let sig = Signature {
            text: rest,
            type_params: tps,
            scope: &scope,
            ctx: self.ctx,
        }
        .spec()?;
        let ptr_recv = recv_raw.as_deref().is_some_and(|r| r.starts_with('*'));
        let recv = match recv_raw {
            Some(r) => {
                let names = recv_tparams(&r).unwrap_or_default();
                self.ctx.qualify(&r, &names)
            }
            None => String::new(),
        };
        Some(FuncSpec {
            name: name.to_string(),
            ptr_recv,
            recv,
            sig,
            deprecated: String::new(),
            doc: self.doc.to_string(),
            visibility: self.ctx.vis.as_str().to_string(),
        })
    }

    /// Splits off the parenthesised receiver, returning its type text and the rest after it.
    fn receiver(rest: &str) -> Option<(Option<String>, &str)> {
        if !rest.starts_with('(') {
            return Some((None, rest));
        }
        let i = Code(rest).matching('(', ')')?;
        let inner = rest[1..i].trim();
        let ty = match Code(inner).top_space() {
            Some(j) if Code(&inner[..j]).is_ident() => inner[j..].trim(),
            _ => inner,
        };
        Some((Some(ty.to_string()), rest[i + 1..].trim_start()))
    }
}
