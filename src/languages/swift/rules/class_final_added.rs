//! The finality rules: a public class or member gains `final`, so it can no longer be subclassed or
//! overridden.

use super::facts::{gained, kind_is, was_open};
use super::helpers::{finding, pairs, sides};
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

/// CLASS_FINAL_ADDED catches a public class that gains `final`.
///
/// Old: `open class Base`. New: `final class Base`. A subclass of `Base` in another module stops
/// compiling.
///
/// It breaks users because every subclass of the class is now rejected. Exceptions: only an `open`
/// class can be subclassed outside its module, so a public class that was not `open` is not
/// reported; a class that was already `final`, or that gains another modifier only, is not reported
/// either.
pub struct ClassFinalAdded;

impl Rule for ClassFinalAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Modifier
    }

    fn id(&self) -> &'static str {
        "CLASS_FINAL_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {symbol} became final"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let (old, new) = sides(conn, pair)?;
        Ok(pairs(&old, &new)
            .into_iter()
            .filter(|(before, after)| {
                kind_is(after, SymbolKind::Class)
                    && was_open(before)
                    && gained(before, after, "final")
            })
            .map(|(_, after)| finding(self, after, &[("symbol", &after.qualified_name)]))
            .collect())
    }
}
