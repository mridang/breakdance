//! The Ruby language adapter: turns the HTML pages of YARD and RDoc into snapshots, and exposes the
//! Ruby rules. `parsers` holds one folder per generator: `parsers::yard::page` describes a YARD
//! page as a spec and reads it through views, and `parsers::rdoc::page` does the same for an RDoc
//! page. `rbs` reads signature text, `doc` reads docstrings and tags, `types` reads type text, and
//! `convert` builds the snapshot from the pages' namespaces.

/// Builds the snapshot from the namespaces the pages document.
mod convert;
/// The documentation of an object: its docstring as text and its tags.
mod doc;
/// The model every generator's reader fills: namespaces, constants, blocks and parameters.
mod model;
/// The parser entry points: the Ruby language parser and the HTML adapter.
pub mod parser;
/// The readers of each documentation generator's HTML, one folder per generator.
mod parsers;
/// RBS signature text: a method's parameters and return type, or an attribute's type.
mod rbs;
/// The Ruby breaking-change rules.
pub mod rules;
/// Ruby type text read into type references.
mod types;
