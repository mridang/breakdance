//! The Ruby language adapter: turns YARD HTML pages into snapshots, and exposes the Ruby rules.
//! `page` describes a YARD page as a spec and reads it through views, `doc` reads docstrings and
//! tags, `types` reads type text, and `convert` builds the snapshot from the pages' namespaces.

/// Builds the snapshot from the namespaces the pages document.
mod convert;
/// The documentation of an object: its docstring as text and its tags.
mod doc;
/// The page spec of a YARD class or module page, and the views over what it reads.
mod page;
/// The parser entry points: the Ruby language parser and the HTML adapter.
pub mod parser;
/// The Ruby breaking-change rules.
pub mod rules;
/// Ruby type text read into type references.
mod types;
