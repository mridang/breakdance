use crate::ir::schema::{self, ParamRow, TypeRow};
use crate::model::{Param, Signature, TypeRef};
use anyhow::{Context, Result};
use rusqlite::Connection;
use serde::de::DeserializeOwned;

/// Parses a stored raw word back into the model enum it was written from.
pub(super) fn from_word<T: DeserializeOwned>(word: &str) -> Result<T> {
    serde_json::from_value(serde_json::Value::String(word.to_string()))
        .with_context(|| format!("unknown model word {word:?}"))
}

/// One type reference, with its arguments read recursively.
pub fn type_ref(conn: &Connection, type_id: i64) -> Result<TypeRef> {
    let row: TypeRow = schema::type_row(conn, type_id)?;
    let args = schema::type_args_of(conn, type_id)?
        .into_iter()
        .map(|arg| type_ref(conn, arg))
        .collect::<Result<Vec<_>>>()?;
    Ok(TypeRef {
        text: row.text,
        origin: from_word(row.origin.as_str())?,
        target: row.target_name,
        args,
        nullable: row.nullable,
    })
}

pub(super) fn optional_type(conn: &Connection, type_id: Option<i64>) -> Result<Option<TypeRef>> {
    type_id.map(|id| type_ref(conn, id)).transpose()
}

fn param(conn: &Connection, row: ParamRow) -> Result<Param> {
    Ok(Param {
        name: row.name,
        kind: from_word(&row.source_kind)?,
        ty: optional_type(conn, row.type_id)?,
        optional: row.optional,
        default: row.default_text,
    })
}

pub(super) fn signature(conn: &Connection, symbol_id: i64) -> Result<Option<Signature>> {
    let Some(row) = schema::signature_of(conn, symbol_id)? else {
        return Ok(None);
    };
    let params = schema::params_of(conn, symbol_id)?
        .into_iter()
        .map(|p| param(conn, p))
        .collect::<Result<Vec<_>>>()?;
    let throws = schema::throws_of(conn, symbol_id)?
        .into_iter()
        .map(|t| type_ref(conn, t))
        .collect::<Result<Vec<_>>>()?;
    Ok(Some(Signature {
        params,
        returns: optional_type(conn, row.returns_type_id)?,
        throws,
    }))
}
