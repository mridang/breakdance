//! The Java language adapter: turns javadoc JSON and javadoc HTML into snapshots and exposes the Java breakage rules.

mod convert;
mod dump;
mod html;
/// The javadoc JSON and HTML parser, and the `LanguageParser` it implements.
pub mod parser;
/// The Java breakage rules, one struct per rule.
pub mod rules;
