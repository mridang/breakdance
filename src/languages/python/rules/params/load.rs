//! The parameter list of one function, read from the IR with the kinds and defaults the rules
//! compare.

use crate::ir::schema::{params_of, type_row};
use crate::ir::vocab::ParamKind;
use anyhow::Result;
use rusqlite::Connection;

/// One parameter of a callable, as the rules read it.
pub(super) struct Param {
    pub(super) name: String,
    pub(super) position: i64,
    pub(super) kind: Option<ParamKind>,
    pub(super) optional: bool,
    pub(super) default: Option<String>,
    /// The annotation text, `None` when the parameter has none.
    pub(super) ty: Option<String>,
}

/// The parameter list of a symbol, in position order.
pub(super) fn load(conn: &Connection, symbol_id: i64) -> Result<Vec<Param>> {
    let mut out = Vec::new();
    for p in params_of(conn, symbol_id)? {
        let ty = match p.type_id {
            Some(id) => Some(type_row(conn, id)?.text),
            None => None,
        };
        out.push(Param {
            name: p.name,
            position: p.position,
            kind: p.param_kind,
            optional: p.optional,
            default: p.default_text,
            ty,
        });
    }
    Ok(out)
}

/// Griffe's name for a parameter kind, the words the removed Cozo table read.
pub(super) fn griffe(kind: Option<ParamKind>) -> &'static str {
    match kind {
        Some(ParamKind::PositionalOnly) => "positional_only",
        Some(ParamKind::PositionalOrKeyword) => "positional",
        Some(ParamKind::KeywordOnly) => "keyword_only",
        Some(ParamKind::VarPositional) => "variadic",
        Some(ParamKind::VarKeyword) => "keyword_variadic",
        None => "",
    }
}

pub(super) fn has_variadic(params: &[Param]) -> bool {
    params.iter().any(|p| griffe(p.kind) == "variadic")
}

pub(super) fn has_keyword_variadic(params: &[Param]) -> bool {
    params.iter().any(|p| griffe(p.kind) == "keyword_variadic")
}
