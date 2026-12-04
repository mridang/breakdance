//! The METHOD_DECLARATION_REMOVED breakage rule, one of the Java rules over the IR.

use super::breakage::run;
use super::common::public_or_protected;
use super::facts::Side;
use super::removal::removal;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

fn method_removed(old: &Side, new: &Side) -> Vec<String> {
    removal(
        old,
        new,
        |m, own| own && m.kind == Some(SymbolKind::Method) && public_or_protected(m),
        false,
    )
}

/// Catches a public or protected method declared by a public class that the new side no longer has,
/// including one whose parameter list changed.
/// Example: `public void run(int n)` becomes `public void run()`.
/// It breaks users because every call to the method stops compiling.
/// Exceptions: methods the class still inherits (see METHOD_REMOVED_IN_SUPERCLASS), and private
/// methods.
pub struct MethodDeclarationRemoved;

impl Rule for MethodDeclarationRemoved {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Removed
    }

    fn id(&self) -> &'static str {
        "METHOD_DECLARATION_REMOVED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "public {kind} {symbol} was removed"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, method_removed)
    }
}
