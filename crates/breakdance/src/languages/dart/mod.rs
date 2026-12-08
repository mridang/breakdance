//! The Dart language adapter: turns `dart doc` HTML pages into snapshots, and exposes the Dart
//! rules. `parsers` holds the reader of each generator's HTML, `types` reads type text, and
//! `convert` builds the snapshot from the pages.

/// Builds the snapshot from the pages of a package.
mod convert;
/// The parser entry points: the Dart language parser and the HTML adapter.
pub mod parser;
/// The readers of each documentation generator's HTML, one folder per generator.
mod parsers;
/// The Dart breaking-change rules.
pub mod rules;
/// Dart type text read into type references.
mod types;
