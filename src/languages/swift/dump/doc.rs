//! The doc comment of a symbol.

use super::doc_line::DocLine;

/// The doc comment of a symbol.
#[derive(Clone, Default)]
pub(crate) struct Doc {
    /// The lines of the comment.
    pub(crate) lines: Vec<DocLine>,
}
