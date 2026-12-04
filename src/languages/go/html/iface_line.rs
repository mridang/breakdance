//! One line of an interface body: a method, an embedded interface or type, or a type union.

use super::code::Code;
use super::context::Context;
use super::signature::Signature;
use crate::languages::go::dump::{FuncSpec, TypeSpec};

/// One interface line, read against the receiver it belongs to and the type parameters in scope.
pub struct InterfaceLine<'a> {
    pub line: &'a str,
    pub recv: &'a str,
    pub ctx: &'a Context<'a>,
    pub scope: &'a [String],
}

impl InterfaceLine<'_> {
    /// Adds the method or the embedded type the line declares to the type. Unions are skipped.
    pub fn push_to(&self, ty: &mut TypeSpec) {
        let name = Code(self.line).ident_prefix();
        let rest = &self.line[name.len()..];
        if !name.is_empty() && rest.starts_with('(') {
            let sig = Signature {
                text: rest,
                type_params: vec![],
                scope: self.scope,
                ctx: self.ctx,
            }
            .spec();
            if let Some(sig) = sig {
                ty.interface_methods.push(FuncSpec {
                    name: name.to_string(),
                    recv: self.recv.to_string(),
                    ptr_recv: false,
                    sig,
                    deprecated: String::new(),
                    doc: String::new(),
                    visibility: self.ctx.vis.as_str().to_string(),
                });
            }
        } else if !self.line.contains('|') && !self.line.starts_with('~') {
            ty.embeds.push(self.ctx.qualify(self.line, self.scope));
        }
    }
}
