//! The Java language adapter: turns javadoc HTML into snapshots and exposes the Java breakage
//! rules. The pages are read through the shared HTML core in `base::html`, with the `signature`
//! text readers and the `constants_page` reader, into the typed model in `model`; `class_page`
//! reads each class page, `convert` builds the snapshot and `ext` writes the JSON the symbols
//! carry.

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
/// The javadoc HTML parser, and the `LanguageParser` it implements.
pub mod parser;
/// The Java breakage rules, one struct per rule.
pub mod rules;
/// The text readers for signatures: type text, annotations, parameters and modifiers.
mod signature;
