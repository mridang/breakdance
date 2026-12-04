//! One loaded symbol of a snapshot and one parameter of it, with the facts the TypeScript rules
//! read.

use super::group::Group;
use crate::ir::schema::SymbolRow;

/// One parameter, by position.
pub(crate) struct ParamFact {
    pub(crate) position: i64,
    pub(crate) name: String,
    pub(crate) variadic: bool,
    pub(crate) optional: bool,
    pub(crate) ty: Option<String>,
    /// The default value as source text, when the parameter has one.
    pub(crate) default: Option<String>,
}

/// One symbol of a snapshot with the facts the rules read about it.
pub(crate) struct Member {
    pub(crate) row: SymbolRow,
    pub(crate) path: String,
    pub(crate) group: Option<Group>,
    pub(crate) readonly: bool,
    pub(crate) is_static: bool,
    pub(crate) is_abstract: bool,
    /// Declared type text of a property or field.
    pub(crate) ty: Option<String>,
    /// The `optional` keyword. The normalised modifier vocabulary has no word for it, so the raw
    /// keyword is what identifies it.
    pub(crate) optional: bool,
    pub(crate) params: Vec<ParamFact>,
    pub(crate) returns: Option<String>,
    pub(crate) bases: Vec<String>,
}

impl Member {
    /// The kind word a message shows: the normalised kind, else the raw word.
    pub(crate) fn kind_word(&self) -> String {
        self.row
            .kind
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|| self.row.source_kind.clone())
    }
}
