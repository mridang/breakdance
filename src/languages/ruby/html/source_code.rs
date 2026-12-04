//! The source-code table of a member: the `File ..., line ...` line YARD prints under it.

use super::element::Element;
use super::source_location::SourceLocation;

/// The `table.source_code` element of a member's detail block.
#[derive(Clone, Copy)]
pub(crate) struct SourceCode<'a>(Element<'a>);

impl<'a> SourceCode<'a> {
    const INFO: &'static str = ".info.file";
    const FILE_START: &'static str = "File '";

    /// Wraps a source-code table.
    pub(crate) fn new(table: Element<'a>) -> Self {
        Self(table)
    }

    /// The file and line from `# File 'lib/x.rb', line 12`.
    pub(crate) fn location(&self) -> SourceLocation {
        let info = self
            .0
            .first(Self::INFO)
            .map(|e| e.raw_text())
            .unwrap_or_default();
        let file = info
            .split_once(Self::FILE_START)
            .and_then(|(_, r)| r.split_once('\''))
            .map(|(f, _)| f.to_string());
        let line = info
            .rsplit_once("line ")
            .and_then(|(_, n)| n.trim().parse::<u64>().ok());
        SourceLocation { file, line }
    }
}
