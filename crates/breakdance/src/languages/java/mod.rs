//! The Java language adapter: turns javadoc HTML into snapshots, and exposes the Java rules.
//! `parsers` holds the reader of each generator's HTML, `types` reads signature and type text,
//! and `convert` builds the snapshot from the class pages.

/// Builds the snapshot from the class pages.
mod convert;
/// The parser entry points: the Java language parser and the HTML adapter.
pub mod parser;
/// The readers of each documentation generator's HTML, one folder per generator.
mod parsers;
/// The Java breakage rules, one struct per rule.
pub mod rules;
/// Java signature and type text, read into parts and type references.
mod types;
