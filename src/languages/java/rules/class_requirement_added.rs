//! The CLASS_REQUIREMENT_ADDED breakage rule, one of the Java rules over the IR.

use super::abstract_added::abstract_method_added;
use super::breakage::run;
use super::facts::Side;
use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair};
use crate::ir::vocab::SymbolKind;
use anyhow::Result;
use rusqlite::Connection;

fn abstract_method_added_to_class(old: &Side, new: &Side) -> Vec<String> {
    abstract_method_added(old, new, SymbolKind::Class)
}

/// Catches a public abstract class that gains an abstract method the old side did not have.
/// Example: `public abstract class Shape {}` gains `public abstract double area();`.
/// It breaks users because every existing subclass that does not define the method stops compiling.
/// Exceptions: classes that are not abstract, and methods the old side already declared.
pub struct ClassRequirementAdded;

impl Rule for ClassRequirementAdded {
    fn category(&self) -> crate::ir::rule::Category {
        crate::ir::rule::Category::Added
    }

    fn id(&self) -> &'static str {
        "CLASS_REQUIREMENT_ADDED"
    }

    fn severity(&self) -> Severity {
        Severity::Breaking
    }

    fn message(&self) -> &'static str {
        "{kind} {symbol} gained an abstract method that subclasses must implement"
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        run(self, conn, pair, abstract_method_added_to_class)
    }
}
