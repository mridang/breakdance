//! The Ruby language adapter: turns the HTML pages of YARD and RDoc into snapshots, and exposes the
//! Ruby rules. `page` describes a YARD page as a spec and reads it through views, `rdoc` does the
//! same for an RDoc page, `rbs` reads signature text, `doc` reads docstrings and tags, `types`
//! reads type text, and `convert` builds the snapshot from the pages' namespaces.

/// Builds the snapshot from the namespaces the pages document.
mod convert;
/// The documentation of an object: its docstring as text and its tags.
mod doc;
/// The page spec of a YARD class or module page, and the views over what it reads.
mod page;
/// The parser entry points: the Ruby language parser and the HTML adapter.
pub mod parser;
/// RBS signature text: a method's parameters and return type, or an attribute's type.
mod rbs;
/// RDoc's HTML pages, read into the same namespaces as YARD's.
mod rdoc;
/// The Ruby breaking-change rules.
pub mod rules;
/// Ruby type text read into type references.
mod types;
