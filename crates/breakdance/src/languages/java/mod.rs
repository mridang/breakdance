//! The Java language adapter: turns javadoc HTML into snapshots, and exposes the Java rules.
//! `page` describes the javadoc pages as specs and reads them through views, `types` reads
//! signature and type text, and `convert` builds the snapshot from the class pages.

/// Builds the snapshot from the class pages.
mod convert;
/// The page specs of the class and constants pages, and the views over what they read.
mod page;
/// The parser entry points: the Java language parser and the HTML adapter.
pub mod parser;
/// The Java breakage rules, one struct per rule.
pub mod rules;
/// Java signature and type text, read into parts and type references.
mod types;
