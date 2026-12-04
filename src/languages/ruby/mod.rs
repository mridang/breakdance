//! The Ruby language adapter: turns YARD HTML pages into snapshots, and exposes the Ruby rules.
//! The pages are read through `node` (the element wrapper) by `class_page`, which reads a class or
//! module page with its `member` and `docstring` readers and `model` types; `convert` builds the
//! snapshot, `ext` writes the JSON the symbols carry, and `signature` holds the text readers.

/// The class and module page reader: reads one YARD page into its entry.
mod class_page;
/// Builds the snapshot from the objects the page readers produce.
mod convert;
/// The documentation readers: a docstring as text, its notes and its tag sections.
mod docstring;
/// The single place that writes a symbol's `ext` JSON.
mod ext;
/// The members of a page: the summary, the constants, and the methods and attributes.
mod member;
/// The Ruby page model: the typed values the page readers produce and the converter reads.
mod model;
/// An element of a YARD page, with the reads the page readers need.
mod node;
/// The parser entry points: the Ruby language parser and the HTML adapter.
pub mod parser;
/// The Ruby breaking-change rules.
pub mod rules;
/// The text readers for signatures: bracket splitting, YARD type notation and parameter lists.
mod signature;
