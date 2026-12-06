//! The TypeScript language adapter: turns TypeDoc HTML pages into snapshots, and exposes the
//! TypeScript rules. `page` describes a TypeDoc page as a spec and reads it through views,
//! `doc` reads comments, labels and sources, `signature` reads signature text, and `convert`
//! builds the snapshot from the pages.

/// Builds the snapshot from the declaration pages.
mod convert;
/// The documentation of a page or a signature: its comment, labels and sources.
mod doc;
/// The members of an object literal type, read into one symbol per member.
mod object;
/// The page spec of a TypeDoc declaration page, and the views over what it reads.
mod page;
/// The parser entry points: the TypeScript language parser and the HTML adapter.
pub mod parser;
/// The re-exports and renamed exports a page lists as references to a declaration.
mod reference;
/// The TypeScript breakage rules.
pub mod rules;
/// Signature text read into its name, type parameters, parameters, type and value.
mod signature;
