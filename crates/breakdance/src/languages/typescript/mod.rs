//! The TypeScript language adapter: turns TypeDoc HTML pages into snapshots, and exposes the
//! TypeScript rules. `parsers` holds the reader of each generator's HTML, `signature` reads
//! signature text, `object` reads object literal types, and `convert` builds the snapshot from the
//! pages.

/// Builds the snapshot from the declaration pages.
mod convert;
/// The members of an object literal type, read into one symbol per member.
mod object;
/// The parser entry points: the TypeScript language parser and the HTML adapter.
pub mod parser;
/// The readers of each documentation generator's HTML, one folder per generator.
mod parsers;
/// The TypeScript breakage rules.
pub mod rules;
/// Signature text read into its name, type parameters, parameters, type and value.
mod signature;
