//! The Go language adapter: turns the HTML pages of Go's docs generators into snapshots, and
//! exposes the Go rules. `parser` detects the generator of each page, `parsers` holds one folder
//! per generator, `decl` reads declaration text, `types` reads type text, and `convert` builds the
//! snapshot from the pages.

/// The reads of the blocks after a heading: paragraphs, declarations and their links.
mod blocks;
/// Builds the snapshot from the package pages.
mod convert;
/// Declaration text read into functions, named types and values.
mod decl;
/// The value of an integer constant expression.
mod fold;
/// The Go package model every generator's reader fills, and the source-link reads it needs.
mod model;
/// The parser entry points: the Go language parser, the generator detection and the HTML adapter.
pub mod parser;
/// One folder per documentation generator, each reading that generator's HTML.
mod parsers;
/// The Go breakage rules.
pub mod rules;
/// Go type text qualified and read into type references.
mod types;
