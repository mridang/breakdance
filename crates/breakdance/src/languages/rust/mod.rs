//! The Rust language adapter: turns the HTML pages stable `cargo doc --no-deps --lib` writes for
//! one crate (`target/doc/<crate>/`) into a snapshot, and exposes the Rust rules. `parsers` holds
//! the rustdoc reader: `parsers::rustdoc::page` describes a rustdoc page as a spec and reads it
//! through views. `decl` reads declaration text,
//! `types` reads type text, and `convert` builds the snapshot from the pages.
//!
//! Pages are recognised by rustdoc's `generator` meta tag, so `all.html` and `help.html` give
//! nothing. Source pages give only the `#[must_use]` marks on the functions and methods they
//! number. A symbol's id is its documented path: `crate::module::Item`, a field
//! `Type.field` (a tuple field `Type.0`), a variant `Enum::Variant` (its fields
//! `Enum::Variant.field`), and a method, associated item or trait item `Type::name`. A re-export of
//! the crate's own item adds its path to the item's `ext["reexported_as"]`; one of another crate's
//! item is an `Other` symbol with `ext["reexport_of"]`. Ids still shared get `#<kind>`.
//!
//! Modules are `Package` symbols, methods (with a `self` receiver) `Method`, variants `EnumCase`,
//! statics `Variable`, associated types `TypeAlias`, and macros `Macro`. Trait impls are
//! `implements` (or `not_implements`) supertypes, listed in `ext["trait_impls"]`; inherent impl
//! items are members of the type, with their impl in `ext["impl_for"]`. A where-clause bound on a
//! declared parameter joins its bounds; other predicates go to `ext["where"]`. `self` is no
//! parameter but `ext["self_receiver"]`. A type resolves through the page's links: `Internal` for
//! the crate, `Builtin` for the standard library and primitives, `External` for other crates, and
//! `TypeParam` for a generic parameter in scope. The root's `ext["html_gaps"]` lists what the
//! HTML cannot give.

/// Rust type text read into type references.
mod attribute;
/// Builds the snapshot from the pages of one crate.
mod convert;
/// Declaration text: generics, where-clauses, headings, impl headers and badges.
mod decl;
/// The entry point: the HTML pages that stable `cargo doc` writes.
pub mod parser;
/// The readers of each documentation generator's HTML, one folder per generator.
mod parsers;
/// The Rust breaking-change rules.
pub mod rules;
mod types;

pub use parser::adapt_html;
