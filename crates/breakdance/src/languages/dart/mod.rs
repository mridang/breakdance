//! The Dart language adapter: turns `dart doc` HTML pages into snapshots, and exposes the Dart
//! rules. `page` describes a page as a spec and reads it through views, `site` reads what the
//! pages say together, `item` reads one member of a row, `types` reads type text, and `convert`
//! builds the snapshot.

/// Builds the snapshot from the pages of a package.
mod convert;
/// One member a summary row declares, and the source its own page shows.
mod item;
/// The page spec of a `dart doc` page, and the views over what it reads.
mod page;
/// The parser entry points: the Dart language parser and the HTML adapter.
pub mod parser;
/// The Dart breaking-change rules.
pub mod rules;
/// The pages of one package, and what they say together.
mod site;
/// Dart type text read into type references.
mod types;
