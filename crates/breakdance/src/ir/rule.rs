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

/// The snapshot a finding's file and line belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origin {
    /// The old snapshot, for a symbol that no longer exists.
    Base,
    /// The new snapshot, for a symbol that still exists.
    Head,
}

impl Origin {
    /// The word the machine-readable outputs carry: `base` or `head`.
    pub fn as_str(self) -> &'static str {
        match self {
            Origin::Base => "base",
            Origin::Head => "head",
        }
    }
}

/// How closely a file and line point at the symbol a finding is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precision {
    /// The symbol's own file and line.
    Exact,
    /// The line of a symbol that encloses it, such as the struct that holds a field.
    Enclosing,
    /// A file, with no line.
    File,
}

impl Precision {
    /// The word the JSON output carries: `exact`, `enclosing` or `file`.
    pub fn as_str(self) -> &'static str {
        match self {
            Precision::Exact => "exact",
            Precision::Enclosing => "enclosing",
            Precision::File => "file",
        }
    }

    /// The precision of a symbol's own location, which has a line or names only a file.
    pub(crate) fn own(line: Option<i64>) -> Precision {
        match line {
            Some(_) => Precision::Exact,
            None => Precision::File,
        }
    }
}

/// A file and line, the snapshot they belong to, and how closely they point at the symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub file: String,
    pub line: Option<i64>,
    pub origin: Origin,
    pub precision: Precision,
}

impl Placement {
    /// The symbol's own location.
    pub(crate) fn new(file: String, line: Option<i64>, origin: Origin) -> Self {
        let precision = Precision::own(line);
        Self {
            file,
            line,
            origin,
            precision,
        }
    }

    /// The same location, taken from a symbol that encloses the one asked about.
    pub(crate) fn enclosing(self) -> Self {
        let precision = match self.line {
            Some(_) => Precision::Enclosing,
            None => Precision::File,
        };
        Self { precision, ..self }
    }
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
    /// The snapshot `file` and `line` belong to: the new one for a symbol that still exists, the
    /// old one for a removed symbol. A finding with no file has it too, when a snapshot declares
    /// its symbol.
    pub side: Option<Origin>,
    /// How closely `file` and `line` point at the symbol. None when the finding has no file.
    pub precision: Option<Precision>,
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
