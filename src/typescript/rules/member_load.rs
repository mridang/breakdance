//! Loads one symbol row with its modifiers, type, parameters, return type and bases into a member.

use super::facts::{base_name, path_of, type_text};
use super::group::group_of;
use super::member::{Member, ParamFact};
use crate::ir::schema::{self, SymbolRow};
use crate::ir::vocab::{Modifier, ParamKind};
use anyhow::Result;
use rusqlite::Connection;

impl Member {
    /// Reads the facts of one row from the stored tables.
    pub(crate) fn load(conn: &Connection, row: SymbolRow) -> Result<Member> {
        let modifiers = schema::modifiers_of(conn, row.id)?;
        let readonly = modifiers
            .iter()
            .any(|m| m.modifier == Some(Modifier::Readonly));
        let is_static = modifiers
            .iter()
            .any(|m| m.modifier == Some(Modifier::Static));
        let is_abstract = modifiers
            .iter()
            .any(|m| m.modifier == Some(Modifier::Abstract));
        let optional = modifiers.iter().any(|m| m.source_keyword == "optional");
        let ty = type_text(conn, row.type_id)?;
        let mut params = Vec::new();
        for p in schema::params_of(conn, row.id)? {
            params.push(ParamFact {
                position: p.position,
                name: p.name,
                variadic: p.param_kind == Some(ParamKind::VarPositional),
                optional: p.optional,
                ty: type_text(conn, p.type_id)?,
                default: p.default_text,
            });
        }
        let returns = match schema::signature_of(conn, row.id)? {
            Some(sig) => type_text(conn, sig.returns_type_id)?,
            None => None,
        };
        let mut bases = Vec::new();
        for relation in schema::relations_of(conn, row.id)? {
            bases.push(base_name(conn, relation.type_id)?);
        }
        Ok(Member {
            path: path_of(&row),
            group: group_of(&row),
            readonly,
            is_static,
            is_abstract,
            ty,
            optional,
            params,
            returns,
            bases,
            row,
        })
    }
}
