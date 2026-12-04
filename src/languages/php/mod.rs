//! The PHP language adapter: turns phpDocumentor's `structure.xml` and its HTML pages into
//! snapshots, and exposes the PHP rules. `page` describes an HTML page as a spec and reads it
//! through views, `xml` reads the `structure.xml` into a tree and views, `doc` reads docblocks,
//! `types` reads type text, and `convert` builds the snapshot from either.

/// Builds the snapshot from the pages or the `structure.xml`.
mod convert;
/// A docblock's description and tags.
mod doc;
/// The page spec of a phpDocumentor HTML page, and the views over what it reads.
mod page;
/// The parser entry points: the HTML pages and the `structure.xml`.
pub mod parser;
/// The PHP breaking-change rules, one struct per rule.
pub mod rules;
/// PHP type text read into type references.
mod types;
/// The `structure.xml` read into an element tree, and the views over its declarations.
mod xml;
