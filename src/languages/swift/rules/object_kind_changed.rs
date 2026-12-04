//! The kind rule: a public symbol that keeps its name but changes its declaration kind.

use super::helpers::{finding, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// OBJECT_KIND_CHANGED catches a public symbol whose declaration kind changes between the
/// snapshots.
///
/// Old: `public var limit: Int`. New: `public func limit() -> Int`. Code that reads `limit` as a
/// property or assigns to it stops compiling.
///
/// It breaks users because the same name now means another kind of declaration. Exceptions: a
/// variable that becomes a constant keeps its kind family, so it is not reported; the readonly
/// rule covers that change instead.
pub struct ObjectKindChanged;

impl Rule for ObjectKindChanged {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Kind
    }

    fn id(&self) -> &'static str {
        "OBJECT_KIND_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} changed kind from {from} to {to}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            if before.kind == after.kind || (before.kind == "Variable" && after.kind == "Constant")
            {
                continue;
            }
            out.push(finding(
                self,
                after,
                &[
                    ("symbol", name),
                    ("from", &before.kind),
                    ("to", &after.kind),
                ],
            ));
        }
        Ok(out)
    }
}
