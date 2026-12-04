//! A named type declaration: its kind, its type parameters and, for structs and interfaces, its
//! fields and methods.

use super::body::Body;
use super::code::Code;
use super::context::Context;
use super::field_line::FieldLine;
use super::iface_line::InterfaceLine;
use super::type_params::TypeParams;
use crate::languages::go::dump::TypeSpec;

/// One type declaration with its docstring, read against its package.
pub struct TypeDecl<'a> {
    pub text: &'a str,
    pub doc: &'a str,
    pub ctx: &'a Context<'a>,
}

impl TypeDecl<'_> {
    /// The type spec, or none when the text does not declare a named type.
    pub fn spec(&self) -> Option<TypeSpec> {
        let d = self.text.trim().strip_prefix("type ")?.trim_start();
        let name = Code(d).ident_prefix();
        if name.is_empty() {
            return None;
        }
        let mut rest = d[name.len()..].trim_start();
        let mut tps = vec![];
        if rest.starts_with('[')
            && let Some(i) = Code(rest).matching('[', ']')
            && !rest[1..i].trim().is_empty()
            && !rest[1..i].starts_with(|c: char| c.is_ascii_digit())
        {
            tps = TypeParams(&rest[1..i]).decls(self.ctx);
            rest = rest[i + 1..].trim_start();
        }
        let scope: Vec<String> = tps.iter().map(|p| p.name.clone()).collect();
        let recv = self.ctx.receiver(name, &scope);
        let mut ty = TypeSpec {
            name: name.to_string(),
            kind: String::new(),
            type_params: tps,
            underlying: String::new(),
            alias_of: String::new(),
            fields: vec![],
            embeds: vec![],
            interface_methods: vec![],
            methods: vec![],
            deprecated: String::new(),
            doc: self.doc.to_string(),
            visibility: self.ctx.vis.as_str().to_string(),
        };
        if let Some(r) = rest.strip_prefix("= ") {
            ty.kind = "alias".into();
            ty.alias_of = self.ctx.qualify(r, &scope);
        } else if rest.starts_with("struct") || rest.starts_with("interface") {
            let is_struct = rest.starts_with("struct");
            ty.kind = if is_struct { "struct" } else { "interface" }.into();
            let open = rest.find('{')?;
            let close = open + Code(&rest[open..]).matching('{', '}')?;
            for line in Body(&rest[open + 1..close]).lines() {
                let line = Body::strip_comment(&line).to_string();
                if line.is_empty() {
                    continue;
                }
                if is_struct {
                    FieldLine {
                        line: &line,
                        ctx: self.ctx,
                        scope: &scope,
                    }
                    .push_to(&mut ty);
                } else {
                    InterfaceLine {
                        line: &line,
                        recv: &recv,
                        ctx: self.ctx,
                        scope: &scope,
                    }
                    .push_to(&mut ty);
                }
            }
        } else {
            ty.kind = "defined".into();
            ty.underlying = self.ctx.qualify(rest, &scope);
        }
        for f in &mut ty.fields {
            f.visibility = self.ctx.vis.as_str().to_string();
        }
        Some(ty)
    }
}
