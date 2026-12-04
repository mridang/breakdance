//! The PHP language adapter: turns the phpDocumentor `structure.xml` and phpDocumentor HTML into
//! snapshots, and exposes the PHP breaking-change rules. The HTML is read into the typed input
//! (`input`), which the converter (`convert`) turns into symbols.

pub mod phpdoc;
pub mod rules;

mod convert;
mod input;
