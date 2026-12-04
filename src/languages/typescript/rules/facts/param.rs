//! One parameter of a symbol, by position, with the facts the parameter rules compare.

use super::type_text::TypeText;
use crate::ir::schema::ParamRow;
use crate::ir::vocab::ParamKind;
use anyhow::Result;
use rusqlite::Connection;

/// One parameter, by position.
pub(crate) struct ParamFact {
    pub(crate) position: i64,
    pub(crate) name: String,
    pub(crate) variadic: bool,
    pub(crate) optional: bool,
    pub(crate) ty: Option<TypeText>,
    /// The default value as source text, when the parameter has one.
    pub(crate) default: Option<String>,
}

impl ParamFact {
    /// Reads one stored parameter row with its type text.
    pub(crate) fn load(conn: &Connection, p: ParamRow) -> Result<ParamFact> {
        Ok(ParamFact {
            position: p.position,
            name: p.name,
            variadic: p.param_kind == Some(ParamKind::VarPositional),
            optional: p.optional,
            ty: TypeText::load(conn, p.type_id)?,
            default: p.default_text,
        })
    }

    /// A parameter a caller must pass: neither optional nor a rest parameter.
    pub(crate) fn is_required(&self) -> bool {
        !self.optional && !self.variadic
    }

    /// The declared type text, or the empty string when there is none.
    pub(crate) fn type_str(&self) -> &str {
        self.ty.as_ref().map_or("", TypeText::as_str)
    }

    /// True when this parameter's type is assignable to the newer one, so the change widens it.
    pub(crate) fn widened_to(&self, newer: &ParamFact) -> bool {
        match (&self.ty, &newer.ty) {
            (Some(old), Some(new)) => old.assignable_to(new),
            _ => false,
        }
    }
}
