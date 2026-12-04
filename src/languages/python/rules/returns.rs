//! RETURN_CHANGED_TYPE (Griffe's ReturnChangedTypeBreakage): Griffe only reports a return
//! annotation that disappeared. Any other change of the return type counts as compatible.

use super::view::{Comparison, finding};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::schema::{signature_of, type_row};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a return annotation that disappears, which is the only return-type change Griffe reports
/// as breaking.
/// Old: `def f() -> int`; new: `def f()`.
/// Code that uses the result as a typed value loses the type information it relied on.
/// Exceptions: any other change of the return type counts as compatible.
pub struct ReturnChangedType;

const MESSAGE: &str = "return type of {symbol} changed: {detail}";

/// The return annotation text of a callable, if it has one.
fn return_text(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
    let Some(id) = signature_of(conn, symbol_id)?.and_then(|s| s.returns_type_id) else {
        return Ok(None);
    };
    Ok(Some(type_row(conn, id)?.text))
}

impl Rule for ReturnChangedType {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "RETURN_CHANGED_TYPE"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        MESSAGE
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let cmp = Comparison::load(conn, pair)?;
        let mut out = Vec::new();
        for p in cmp
            .pairs()
            .into_iter()
            .filter(|p| p.go == "function" && p.gn == "function")
        {
            let Some(old) = return_text(conn, p.old.id)? else {
                continue;
            };
            if return_text(conn, p.new.id)?.is_none() {
                out.push(finding(self, p.new, &format!("{old} -> (none)")));
            }
        }
        Ok(out)
    }
}
