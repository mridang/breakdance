//! The PHP language adapter: turns the phpDocumentor `structure.xml` and phpDocumentor HTML into
//! snapshots, and exposes the PHP breaking-change rules. The HTML pages are read into the typed
//! model in `model`, through the `node` element wrapper, the `article` and `signature` readers,
//! then `class_page` and `file_page` read each page, `convert` builds the symbols and `ext` writes
//! the JSON the symbols carry. The `structure.xml` is read through `xml` and `xml_symbol`.

/// The adapter entry points: the HTML pages and the `structure.xml`, with the decisions they
/// follow.
pub mod parser;
/// The PHP breaking-change rules, one struct per rule.
pub mod rules;

/// The article elements of a page: the kind token, signature, summary and `found in` aside.
mod article;
/// The class page reader: one phpDocumentor class page, read into its class.
mod class_page;
/// Builds the symbols from the language's model.
mod convert;
/// Docblocks: the tags, the deprecation and the template parameters.
mod doc;
/// The single place that writes a symbol's `ext` JSON.
mod ext;
/// The file page reader: one phpDocumentor file page, read into its namespace-level functions.
mod file_page;
/// The language's own model of the pages: classes, members, functions and literal values.
mod model;
/// An element of a rendered page, with the reads the page readers need.
mod node;
/// The signature block of a declaration, and the type fragments it shows.
mod signature;
/// Type names: the naming context, type expressions, namespaces and type-parameter scopes.
mod types;
/// The `structure.xml` tree: the document read into elements.
mod xml;
/// The symbols of a `structure.xml`, read from its element tree.
mod xml_symbol;

/// The `phpdoc` path that the adapter dispatch uses for the entry points.
pub use parser as phpdoc;
