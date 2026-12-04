//! The INTERFACE_METHOD_ADDED rule: a public Go interface gained an exported method.

use super::facts::change::Change;
use super::facts::hit::Hit;
use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use anyhow::Result;
use rusqlite::Connection;

/// Breaking rule: a public interface has an exported method in the new snapshot that it did not
/// have before.
///
/// It catches each exported method name of a public interface that is absent from the old
/// interface's method set. Unexported method names are ignored, because other packages cannot
/// implement them.
///
/// Example: `Reader` gained `Flush`. The rule reports `public example.com/lib.Reader gained method
/// Flush`.
///
/// It breaks users because every existing type that implements the interface no longer satisfies
/// it until it adds the new method.
///
/// Exceptions: a method that was already present is not reported, and an unexported method is
/// never reported.
pub struct InterfaceMethodAdded;

impl Rule for InterfaceMethodAdded {
    fn id(&self) -> &'static str {
        "INTERFACE_METHOD_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn category(&self) -> Category {
        Category::Added
    }

    fn message(&self) -> &'static str {
        "public {symbol} gained method {detail}"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let change = Change::load(conn, pair)?;
        let hits: Vec<Hit> = change
            .public_pairs()
            .into_iter()
            .filter(|pair| pair.old.is_interface() && pair.new.is_interface())
            .filter_map(|pair| {
                change
                    .new()
                    .methods_of(pair.new.qualified())
                    .map(|after| (pair, after))
            })
            .flat_map(|(pair, after)| {
                after
                    .iter()
                    .filter(|name| {
                        name.starts_with(char::is_uppercase)
                            && !change.old().has_method(pair.old.qualified(), name)
                    })
                    .map(|name| Hit::about(pair.new, name.clone()))
                    .collect::<Vec<_>>()
            })
            .collect();
        Ok(hits.into_iter().map(|hit| hit.into_finding(self)).collect())
    }
}
