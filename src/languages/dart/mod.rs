//! The Dart language adapter: turns `dart doc` HTML pages into snapshots, and exposes the Dart
//! rules. `site` reads the pages of a package into the typed `model`, through the `node` element
//! wrapper and the page readers (`library_page`, `decl_page`, `member_page`), with `member`, `row`,
//! `signature` and `link` for the rows, signatures and type text they read. `convert` builds the
//! snapshot and `ext` writes the JSON the symbols carry.

/// The names the Dart builtins a type may name.
mod builtins;
/// Builds the snapshot from the typed package the readers produce.
mod convert;
/// Reads a declaration page: a class, mixin, enum, extension or extension type.
mod decl_page;
/// Docstrings in both directions: description text to `///` lines, and raw docs back to text.
mod docs;
/// The single place that writes a symbol's `ext` JSON.
mod ext;
/// Reads a library page: its functions, properties, constants and typedefs.
mod library_page;
/// The type text a page reads, the type links it makes and the names it leaves unlinked.
mod link;
/// The member row reader: the kind of a summary row and the entry it becomes.
mod member;
/// Reads a member's own page: its owner and the source it declares.
mod member_page;
/// The typed package model: entries, signatures, parameters and the member sources.
mod model;
/// An element of a dartdoc page, with the reads the page readers need.
mod node;
/// Parses a page's heading and kind, and the page-level facts every page states.
mod page_kind;
/// The Dart adapter's entry point: parses `dart doc` HTML and reports the snapshot.
pub mod parser;
/// The summary rows of a page: each member as a `dt` with the `dd` that describes it.
mod row;
/// The Dart breakage rules, one module per rule family.
pub mod rules;
/// The text readers for signatures: parameters, type parameters and declared source text.
mod signature;
/// Reads the pages of one package into the typed model, with the notes for what it leaves out.
mod site;
/// Reads a type from its text and resolves its origin, and marks the type parameters in scope.
mod types;
