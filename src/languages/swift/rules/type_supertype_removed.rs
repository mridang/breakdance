//! The conformance rule: a public type stops listing a supertype or conformance it had.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// TYPE_SUPERTYPE_REMOVED catches a public type that no longer lists a supertype or conformance it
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
pub struct TypeSupertypeRemoved;

impl Rule for TypeSupertypeRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Supertype
    }

    fn id(&self) -> &'static str {
        "TYPE_SUPERTYPE_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} removed conformance to {conformance}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .flat_map(|c| {
                c.lost_supertypes().into_iter().map(move |ty| {
                    c.new().finding(
                        self,
                        &[("symbol", &c.new().qualified_name), ("conformance", ty)],
                    )
                })
            })
            .collect())
    }
}
