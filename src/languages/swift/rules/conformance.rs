//! The conformance rule: a public type stops listing a supertype or conformance it had.

use super::helpers::{finding, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::BTreeSet;

/// CONFORMANCE_REMOVED catches a public type that no longer lists a supertype or conformance it
/// had.
///
/// Old: `public struct Token: Codable, Hashable`. New: `public struct Token: Codable`. Code that
/// passes a
/// `Token` where a `Hashable` is needed, or that uses it as a dictionary key, stops compiling.
///
/// It breaks users because every use that relied on the lost protocol no longer type-checks.
/// Exceptions:
/// a conformance that is gained is never reported, and a type that is not public on both sides is
/// skipped.
pub struct ConformanceRemoved;

impl Rule for ConformanceRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::category_table::category_of(self.id())
    }

    fn id(&self) -> &'static str {
        "CONFORMANCE_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} removed conformance to {conformance}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        let mut out = Vec::new();
        for (name, before) in &old {
            let Some(after) = new.get(name) else { continue };
            let kept: BTreeSet<&String> = after.supertypes.iter().collect();
            let lost: BTreeSet<&String> = before
                .supertypes
                .iter()
                .filter(|t| !kept.contains(t))
                .collect();
            for ty in lost {
                out.push(finding(
                    self,
                    after,
                    &[("symbol", name), ("conformance", ty)],
                ));
            }
        }
        Ok(out)
    }
}
