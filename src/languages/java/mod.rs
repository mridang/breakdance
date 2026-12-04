//! The Java language adapter: turns javadoc HTML into snapshots and exposes the Java breakage
//! rules. The pages are read into the typed model in `model`, through the `node` element wrapper,
//! the `signature` text readers and the `constants_page` reader, then `class_page` reads each class
//! page, `convert` builds the snapshot and `ext` writes the JSON the symbols carry.

/// The class page reader: one javadoc class page, read into its type.
mod class_page;
/// The `constant-values.html` reader: the constant values a build declares.
mod constants_page;
/// Builds the snapshot from the class records the page readers produce.
mod convert;
/// The single place that writes a symbol's `ext` JSON.
mod ext;
/// The typed values read from javadoc pages: types, members, parameters and kinds.
mod model;
/// An element of a javadoc page, with the reads the page readers need.
mod node;
/// The javadoc HTML parser, and the `LanguageParser` it implements.
pub mod parser;
/// The Java breakage rules, one struct per rule.
pub mod rules;
/// The text readers for signatures: type text, annotations, parameters and modifiers.
mod signature;
