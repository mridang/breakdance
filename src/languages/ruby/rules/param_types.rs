//! Finds parameters whose declared type text differs between the two sides of a comparison.

use super::params::{keywords, positional};
use crate::ir::schema::{self, ParamRow};
use anyhow::Result;
use rusqlite::Connection;

/// Parameters whose declared type text differs, as (name, old type, new type). Positional
/// parameters are compared by position and only when the count is the same; keywords by name.
pub(crate) fn changed_types(
    conn: &Connection,
    before: &[ParamRow],
    after: &[ParamRow],
) -> Result<Vec<(String, String, String)>> {
    let mut pairs: Vec<(&ParamRow, &ParamRow)> = Vec::new();
    let (old_pos, new_pos) = (positional(before), positional(after));
    if old_pos.len() == new_pos.len() {
        pairs.extend(old_pos.into_iter().zip(new_pos));
    }
    let new_keywords = keywords(after);
    for kw in keywords(before) {
        if let Some(new) = new_keywords.iter().find(|n| n.name == kw.name) {
            pairs.push((kw, new));
        }
    }
    let mut out = Vec::new();
    for (old, new) in pairs {
        if let (Some(old_ty), Some(new_ty)) = (old.type_id, new.type_id) {
            let old_text = schema::type_row(conn, old_ty)?.text;
            let new_text = schema::type_row(conn, new_ty)?.text;
            if old_text != new_text {
                out.push((new.name.clone(), old_text, new_text));
            }
        }
    }
    Ok(out)
}
