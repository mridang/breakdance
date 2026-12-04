//! Adapter for the HTML that stable `cargo doc --no-deps --lib` writes ([`adapt_html`]).
//!
//! # HTML input
//! The pages of one crate (`target/doc/<crate>/`). Item pages (`struct.X.html` and the other kinds)
//! give the declaration, fields, variants, members, impls and docs; module pages give the module
//! and its re-exports. Types are resolved through the page's links (`title` gives the item's path).
//! Trait impls become `implements` supertypes. Auto-trait and blanket impls are listed by name in
//! `ext["auto_traits"]` and `ext["blanket_impls"]`. The root's `ext["html_gaps"]` lists what the
//! HTML cannot give (doc(hidden), derive markers, impls of local traits for foreign types, cfg
//! features beyond the rendered note, `as _` re-exports). Pages are read by their rustdoc
//! `generator` meta tag, so `all.html`, `help.html` and the source pages are skipped.
//!
//! # Ids
//! `Symbol::id` is the effective public path from the crate root, spelled `crate::module::Item`.
//! Re-exports are followed through the module pages (renames, module re-exports and globs).
//! An item reachable under several paths gets one symbol: the path matching its definition path
//! when that is public, otherwise the shortest one (then lexicographically smallest). The other
//! paths are listed in `ext["reexported_as"]`. Members use their own separators so that a field
//! and a getter of the same name cannot collide: fields `Type.field` (tuple fields `Type.0`), enum
//! variants `Enum::Variant` (their fields `Enum::Variant.field`), methods, associated consts and
//! trait items `Type::name`, macros `path!`. If two symbols still share an id, the later ones get a
//! `#<kind>` suffix (or `@<impl type>` when only impl blocks differ).
//!
//! # Kinds
//! Crate root and modules are `Package` (`ext["rust_kind"] = "module"` for modules). Functions
//! and associated fns are `Function`, methods (with a `self` receiver) are `Method`. Variants
//! are `EnumCase`, `static` is `Variable` (modifier `static`), associated types are
//! `TypeAlias`, macros (`macro_rules!` and proc macros) are `Macro`. Re-exports of items from
//! other crates become `Other` symbols with `ext["reexport_of"]`.
//!
//! # Modifiers and annotations
//! Modifiers: `const`, `async`, `unsafe`, `extern "abi"`, `default` (provided trait method),
//! `static`, `mut`, `auto`, `non_exhaustive`. Annotations are the `div.code-attribute` lines of
//! the declaration: `non_exhaustive`, `repr(..)`, `must_use`, `macro_export`, `no_mangle`,
//! `export_name = ".."`, `link_section = ".."`, `target_feature(enable = "..")`.
//!
//! # Generics and signatures
//! `type_params` hold declared type, lifetime (name starts with `'`) and const parameters.
//! Const parameter types are in `ext["const_params"]`. Where-clauses on a declared parameter
//! are merged into its `bounds`; every other predicate is rendered into `ext["where"]`.
//! Members of impl blocks carry `ext["impl_generics"]`, `ext["impl_where"]` and `ext["impl_for"]`.
//! `self` is not a parameter; the receiver is `ext["self_receiver"] = {kind, text}` with kind
//! `value`, `ref`, `ref_mut` or `typed`. A unit return is `returns: None`. `throws` is empty.
//!
//! # Impls
//! Trait impls become `implements` (or `not_implements` for negative impls) supertypes on the
//! implementing symbol. Inherent impl members are emitted as members of the type. Impls whose
//! self type is not a reachable local item become `Extension` symbols with id
//! `impl Trait for Type`.
//!
//! # Other
//! Visibility: `public`, or `default` (inherited: variants, trait items) maps to `Public`;
//! `crate` and `restricted` map to `Internal`. `internal` is set for `__`-prefixed names and
//! unstable items. Public items that no public path reaches (private-in-public) are listed in
//! `Snapshot::unresolved`, as is anything else the adapter cannot map. TypeRef origin is
//! `TypeParam` for generic parameters in scope (lifetimes are not types and keep no origin),
//! `Internal` for the analysed crate, `Builtin` for `std`/`core`/`alloc`, `External` for other
//! crates; `target` is the public id for internal types and the full path
//! (`core::option::Option`) otherwise. Output is sorted by id.

/// Converts the page objects into the snapshot: follows re-exports and sorts the symbols by id.
mod convert;
/// The one place a symbol's Rust extras become JSON: `Symbol::ext`.
mod ext;
/// An item page: the declaration, its generics and type, and the members its page lists.
mod item_page;
/// The member readers: fields, variants, associated items and impl blocks.
mod members;
/// The typed page model: drafts, found members, notes and the item kinds the reader handles.
mod model;
/// A module page, or the crate root: the module, its re-exports and the crate's version.
mod module_page;
/// The page head (kind, module, name and version), the page's links and the page dispatch.
mod page;
/// The public entry point: the HTML pages that stable `cargo doc` writes.
pub mod parser;
/// Text reads of rustdoc elements: which descendants a text skips, where-clauses, docstrings and
/// deprecation badges.
mod read;
/// The Rust breakage rules, one struct per rule.
pub mod rules;
/// Signature text: the bracket scanner, generics, callables, scope and type resolution.
mod signature;

pub use parser::adapt_html;
