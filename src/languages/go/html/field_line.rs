//! One line of a struct body: a named field, a group of names sharing a type, or an embedded type.

use super::code::Code;
use super::context::Context;
use crate::languages::go::dump::{FieldSpec, TypeSpec};

/// One struct field line, read against its package and the type parameters in scope.
pub struct FieldLine<'a> {
    pub line: &'a str,
    pub ctx: &'a Context<'a>,
    pub scope: &'a [String],
}

impl FieldLine<'_> {
    /// Adds the field or fields the line declares to the type. Visibility is set by the caller.
    pub fn push_to(&self, ty: &mut TypeSpec) {
        let (line, tag) = match self.line.find('`') {
            Some(i) => (self.line[..i].trim(), self.line[i..].trim().to_string()),
            None => (self.line.trim(), String::new()),
        };
        let fty = |t: &str| self.ctx.qualify(t, self.scope);
        match Code(line).top_space() {
            None => {
                let t = fty(line);
                let bare = t.trim_start_matches('*');
                let bare = bare.split('[').next().unwrap_or(bare);
                let name = bare.rsplit('.').next().unwrap_or(bare).to_string();
                ty.fields.push(FieldSpec {
                    name,
                    ty: t,
                    tag,
                    embedded: true,
                    visibility: "public".into(),
                });
            }
            Some(_) => {
                let mut names = vec![];
                let mut rest = line;
                while let Some(i) = Code(rest).top_space() {
                    let word = &rest[..i];
                    names.push(word.trim_end_matches(',').to_string());
                    rest = rest[i..].trim_start();
                    if !word.ends_with(',') {
                        break;
                    }
                }
                for n in names {
                    ty.fields.push(FieldSpec {
                        name: n,
                        ty: fty(rest),
                        tag: tag.clone(),
                        embedded: false,
                        visibility: "public".into(),
                    });
                }
            }
        }
    }
}
