//! The PHP rule PROPERTY_VISIBILITY_NARROWED: A property becomes less visible: public to protected
//! or private, or protected to private.

use crate::ir::rule::{Category, Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use crate::languages::php::rules::facts::comparison::Comparison;
use anyhow::Result;
use rusqlite::Connection;

/// A property becomes less visible: public to protected or private, or protected to private.
///
/// Example: `public $name` becomes `private $name`.
///
/// Breaks users who read or write the property from outside the class.
///
/// Exceptions: protected to private is not reported when the owning class is final.
pub struct PropertyVisibilityNarrowed;

impl Rule for PropertyVisibilityNarrowed {
    /// The rule id, as `breaking.txt` names it.
    fn id(&self) -> &'static str {
        "PROPERTY_VISIBILITY_NARROWED"
    }

    /// Every PHP breaking change is reported with breaking severity.
    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    /// The generic category of the rule's findings.
    fn category(&self) -> Category {
        Category::Narrowed
    }

    /// The message template of the rule.
    fn message(&self) -> &'static str {
        "property {symbol} visibility reduced: {detail}"
    }

    /// Loads the old and new snapshots and returns one finding for each breaking change.
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        Ok(Comparison::load(conn, pair)?
            .judge(self, |c| c.visibility_narrowed(SymbolKind::Property)))
    }
}
