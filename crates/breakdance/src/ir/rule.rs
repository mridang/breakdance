//! The rule contract: a rule reads typed queries over the `ir_` tables for a pair of snapshots
//! and returns findings. A rule owns its message template; `render` fills its placeholders.

use anyhow::Result;
use rusqlite::Connection;

pub use super::render::render;
use super::taxonomy::{Code, Facts};

/// How serious a finding is. Only breaking findings fail a check; a review finding is reported
/// for a person to judge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Breaking,
    Review,
}

impl Severity {
    /// The word a report prints for the severity.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Breaking => "breaking",
            Severity::Review => "review",
        }
    }
}

/// The generic category every rule belongs to. The same vocabulary serves every language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// A public symbol or part of one is gone.
    Removed,
    /// Something new appeared that a consumer may not expect.
    Added,
    /// A symbol is less visible than before.
    Narrowed,
    /// A symbol changed what kind of object it is, such as class to interface.
    Kind,
    /// A modifier changed, such as static, final, abstract, readonly or required.
    Modifier,
    /// A declared type changed.
    Type,
    /// A constant or default value changed.
    Value,
    /// The shape of a parameter list changed, such as its order or its kinds.
    Signature,
    /// The supertypes or conformances of a type changed.
    Supertype,
    /// A symbol was marked deprecated.
    Deprecated,
}

impl Category {
    /// The lower-case word a report prints for the category.
    pub fn as_str(self) -> &'static str {
        match self {
            Category::Removed => "removed",
            Category::Added => "added",
            Category::Narrowed => "narrowed",
            Category::Kind => "kind",
            Category::Modifier => "modifier",
            Category::Type => "type",
            Category::Value => "value",
            Category::Signature => "signature",
            Category::Supertype => "supertype",
            Category::Deprecated => "deprecated",
        }
    }
}

/// The `ir_snapshot` ids of the old and the new side of a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotPair {
    pub old: i64,
    pub new: i64,
}

/// One thing a rule found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    /// Qualified name of the symbol the finding is about.
    pub symbol: String,
    pub file: Option<String>,
    pub line: Option<i64>,
    pub message: String,
    /// The structured description of the change.
    pub facts: Facts,
}

pub trait Rule {
    /// Stable identifier, upper snake case.
    fn id(&self) -> &'static str;
    fn severity(&self) -> Severity;
    /// The generic category of the rule's findings, looked up from its id.
    fn category(&self) -> Category;
    /// Message template; `{kind}` and `{symbol}` are the placeholders.
    fn message(&self) -> &'static str;
    /// Every change code the rule can report.
    fn codes(&self) -> &'static [Code];
    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>>;
}
