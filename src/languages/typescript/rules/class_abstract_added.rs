//! CLASS_ABSTRACT_ADDED: a class gains `abstract`.

use super::facts::change::Change;
use super::facts::group::Group;
use super::facts::hit::Hits;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// CLASS_ABSTRACT_ADDED: a class gains `abstract`.
///
/// Example: old `export class Client {}`, new `export abstract class Client {}`.
/// Why: `new Client()` stops compiling.
/// Exceptions: a class that was already abstract.
pub struct ClassAbstractAdded;

impl Rule for ClassAbstractAdded {
    fn id(&self) -> &'static str {
        "CLASS_ABSTRACT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Modifier
    }

    fn message(&self) -> &'static str {
        "{symbol} became abstract"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        Ok(change
            .grouped()
            .into_iter()
            .filter(|p| p.both_are(Group::Class) && p.new.is_abstract && !p.old.is_abstract)
            .map(|p| p.new.hit(""))
            .collect::<Hits>()
            .findings(self))
    }
}
