//! The finality rules: a public class or member gains `final`, so it can no longer be subclassed or
//! overridden.

use super::facts::Sides;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// MEMBER_FINAL_ADDED catches a public method or property that gains `final`.
///
/// Old: `open func render()`. New: `final func render()`. A subclass that overrides `render()`
/// stops compiling.
///
/// It breaks users because the member can no longer be overridden. Exceptions: only an `open`
/// member can be overridden outside its module, so a public member that was not `open` is not
/// reported; only methods and properties are compared, and a member that was already `final` is not
/// reported.
pub struct MemberFinalAdded;

impl Rule for MemberFinalAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "MEMBER_FINAL_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let sides = Sides::load(conn, pair)?;
        Ok(sides
            .paired()
            .into_iter()
            .filter(|c| {
                c.new().is_method_or_property() && c.old().is_open() && c.gained_modifier("final")
            })
            .map(|c| {
                c.new()
                    .finding(self, &[("symbol", &c.new().qualified_name)])
            })
            .collect())
    }
}
