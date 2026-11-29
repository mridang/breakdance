use super::types::SymbolRow;
use rusqlite::Row;
use std::str::FromStr;

/// Reads an optional stored word into its vocabulary type.
pub(in crate::ir::schema) fn word_opt<T: FromStr>(
    row: &Row<'_>,
    col: &str,
) -> rusqlite::Result<Option<T>>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    match row.get::<_, Option<String>>(col)? {
        None => Ok(None),
        Some(text) => text.parse::<T>().map(Some).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
        }),
    }
}

/// Reads a stored word into its vocabulary type.
pub(in crate::ir::schema) fn word<T: FromStr>(row: &Row<'_>, col: &str) -> rusqlite::Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    row.get::<_, String>(col)?.parse::<T>().map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

impl SymbolRow {
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(SymbolRow {
            id: row.get("id")?,
            snapshot_id: row.get("snapshot_id")?,
            kind: word_opt(row, "kind")?,
            source_kind: row.get("source_kind")?,
            visibility: word_opt(row, "visibility")?,
            source_visibility: row.get("source_visibility")?,
            visibility_basis: word_opt(row, "visibility_basis")?,
            parent_id: row.get("parent_id")?,
            parent_name: row.get("parent_name")?,
            name: row.get("name")?,
            qualified_name: row.get("qualified_name")?,
            file: row.get("file")?,
            line: row.get("line")?,
            type_id: row.get("type_id")?,
            value: row.get("value")?,
            docs: row.get("docs")?,
            internal: row.get("internal")?,
            deprecated: row.get("deprecated")?,
            deprecation_message: row.get("deprecation_message")?,
            deprecation_since: row.get("deprecation_since")?,
            deprecation_for_removal: row.get("deprecation_for_removal")?,
        })
    }
}
