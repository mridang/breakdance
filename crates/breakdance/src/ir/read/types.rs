use super::children::{Children, of};
use crate::ir::schema::ParamRow;
use crate::model::{Param, Signature, TypeRef};
use anyhow::{Context, Result};
use serde::de::DeserializeOwned;

/// Parses a stored raw word back into the model enum it was written from.
pub(super) fn from_word<T: DeserializeOwned>(word: &str) -> Result<T> {
    serde_json::from_value(serde_json::Value::String(word.to_string()))
        .with_context(|| format!("unknown model word {word:?}"))
}

impl Children {
    /// One type reference, with its arguments read recursively.
    pub(super) fn type_ref(&self, type_id: i64) -> Result<TypeRef> {
        let row = self
            .types
            .get(&type_id)
            .with_context(|| format!("no ir_type row {type_id}"))?;
        let args = of(&self.type_args, type_id)
            .iter()
            .map(|&arg| self.type_ref(arg))
            .collect::<Result<Vec<_>>>()?;
        Ok(TypeRef {
            text: row.text.clone(),
            origin: from_word(row.origin.as_str())?,
            target: row.target_name.clone(),
            args,
            nullable: row.nullable,
        })
    }

    /// The type reference of an optional type id, none without one.
    pub(super) fn optional_type(&self, type_id: Option<i64>) -> Result<Option<TypeRef>> {
        type_id.map(|id| self.type_ref(id)).transpose()
    }

    /// One parameter of a signature, with its type read through the snapshot's types.
    fn param(&self, row: &ParamRow) -> Result<Param> {
        Ok(Param {
            name: row.name.clone(),
            kind: from_word(&row.source_kind)?,
            ty: self.optional_type(row.type_id)?,
            optional: row.optional,
            default: row.default_text.clone(),
        })
    }

    /// The signature of one symbol, when it has one.
    pub(super) fn signature(&self, symbol_id: i64) -> Result<Option<Signature>> {
        let Some(row) = self.signatures.get(&symbol_id) else {
            return Ok(None);
        };
        let params = of(&self.params, symbol_id)
            .iter()
            .map(|p| self.param(p))
            .collect::<Result<Vec<_>>>()?;
        let throws = of(&self.throws, symbol_id)
            .iter()
            .map(|&t| self.type_ref(t))
            .collect::<Result<Vec<_>>>()?;
        Ok(Some(Signature {
            params,
            returns: self.optional_type(row.returns_type_id)?,
            throws,
        }))
    }
}
