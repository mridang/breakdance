//! The alias targets of import symbols, and the finding a rule reports for one symbol.

use crate::ir::rule::{Finding, Rule, render};
use crate::ir::schema::{SymbolRow, attributes_of};
use anyhow::Result;
use rusqlite::Connection;

/// The resolved target an import alias symbol records (`ext.alias_of`), if it has one.
pub(super) fn alias_target(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
    for attribute in attributes_of(conn, symbol_id)? {
        if attribute.key == "ext.alias_of" {
            return Ok(Some(
                serde_json::from_str::<String>(&attribute.value).unwrap_or(attribute.value),
            ));
        }
    }
    Ok(None)
}

/// The finding for a symbol, with `{detail}` filled from the rule's own detail text.
pub fn finding(rule: &impl Rule, symbol: &SymbolRow, detail: &str) -> Finding {
    let kind = symbol
        .kind
        .map(|k| k.as_str().to_string())
        .unwrap_or_else(|| symbol.source_kind.clone());
    Finding {
        rule: rule.id(),
        severity: rule.severity(),
        symbol: symbol.qualified_name.clone(),
        file: symbol.file.clone(),
        line: symbol.line,
        message: render(
            rule.message(),
            &[
                ("kind", &kind),
                ("symbol", &symbol.qualified_name),
                ("detail", detail),
            ],
        ),
    }
}
