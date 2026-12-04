//! The row shape that the symbol query returns for each symbol.

use rusqlite::Row;

pub(crate) struct SymbolRow {
    pub(crate) id: i64,
    pub(crate) qualified: String,
    pub(crate) name: String,
    pub(crate) kind: Option<String>,
    pub(crate) source_kind: String,
    pub(crate) visibility: Option<String>,
    pub(crate) internal: bool,
    pub(crate) deprecated: bool,
    pub(crate) parent_id: Option<i64>,
    pub(crate) parent_name: Option<String>,
    pub(crate) value: Option<String>,
    pub(crate) type_text: Option<String>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<i64>,
}

impl SymbolRow {
    pub(crate) fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(SymbolRow {
            id: row.get("id")?,
            qualified: row.get("qualified_name")?,
            name: row.get("name")?,
            kind: row.get("kind")?,
            source_kind: row.get("source_kind")?,
            visibility: row.get("visibility")?,
            internal: row.get("internal")?,
            deprecated: row.get("deprecated")?,
            parent_id: row.get("parent_id")?,
            parent_name: row.get("parent_name")?,
            value: row.get("value")?,
            type_text: row.get("type_text")?,
            file: row.get("file")?,
            line: row.get("line")?,
        })
    }
}
