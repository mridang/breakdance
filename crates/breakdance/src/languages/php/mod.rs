//! The PHP language adapter: turns phpDocumentor's HTML pages into snapshots, and exposes the PHP
//! rules. `page` describes an HTML page as a spec and reads it through views, `doc` reads
//! docblocks, `types` reads type text, and `convert` builds the snapshot from the pages.

/// Builds the snapshot from the pages.
mod convert;
/// A docblock's description and tags.
mod doc;
/// The page spec of a phpDocumentor HTML page, and the views over what it reads.
mod page;
/// The pairing key of PHP names, which reads class, function and method names without case.
mod pairing;
/// The parser entry point: the HTML pages.
pub mod parser;
/// The PHP breaking-change rules, one struct per rule.
pub mod rules;
/// PHP type text read into type references.
mod types;

pub(crate) use pairing::pairing_key;
