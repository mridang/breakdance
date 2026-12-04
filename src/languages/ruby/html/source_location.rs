//! Where a member is defined: the file and the line, as YARD's `File 'x.rb', line 12` gives them.

/// The file and line of a definition. Either is none when the page does not name it.
#[derive(Default)]
pub(crate) struct SourceLocation {
    pub(crate) file: Option<String>,
    pub(crate) line: Option<u64>,
}
