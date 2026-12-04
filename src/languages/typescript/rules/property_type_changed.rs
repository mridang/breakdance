//! PROPERTY_TYPE_CHANGED: a property's declared type text changed.

use super::facts::change::Change;
use super::facts::group::Group;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// PROPERTY_TYPE_CHANGED: a property's declared type text changed.
///
/// Example: old `count: number;`, new `count: string;`.
/// Why: reads and writes that used the old type stop compiling.
/// Exceptions: a property that declares no type on one side is not compared.
pub struct PropertyTypeChanged;

impl Rule for PropertyTypeChanged {
    fn id(&self) -> &'static str {
        "PROPERTY_TYPE_CHANGED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Type
    }

    fn message(&self) -> &'static str {
        "{symbol} property type changed: {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| p.both_are(Group::Property))
            .filter_map(|p| p.changed_type())
            .collect::<Hits>()
            .findings(self))
    }
}
