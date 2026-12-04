//! The FIELD_STATIC_ADDED breakage rule, one of the Java rules over the IR.

use super::facts::Change;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Catches a public or protected field of a public class that gains the static modifier.
/// Example: `public int count;` becomes `public static int count;`.
/// It breaks users because instance reads such as `obj.count` stop compiling.
/// Exceptions: fields that were already static, and fields of a non-public container.
pub struct FieldStaticAdded;

impl Rule for FieldStaticAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "FIELD_STATIC_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} became static"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change.report(self, change.fields_made_static()))
    }
}
