//! The Swift language adapter: turns DocC HTML pages into snapshots, and exposes the Swift rules.
//! `page` describes a DocC page as a spec and reads it through views, `decl` reads a declaration's
//! tokens, `types` reads type text, and `convert` builds the snapshot from the pages.

/// Builds the snapshot from the pages.
mod convert;
/// The declaration of a symbol: its introducer, modifiers, generics, parameters and types.
mod decl;
/// The page spec of a DocC page, and the views over what it reads.
mod page;
/// The parser entry points: the Swift language parser and the HTML adapter.
pub mod parser;
/// The Swift breaking-change rules, one struct per rule.
pub mod rules;
/// Swift type text read into type references.
mod types;
