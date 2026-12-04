//! Adapter for rustdoc JSON (`cargo +nightly rustdoc -- -Z unstable-options --output-format json`)
//! and for the HTML that stable `cargo doc --no-deps --lib` writes ([`adapt_html`]).
//!
//! # HTML input
//! The pages of one crate (`target/doc/<crate>/`). Item pages (`struct.X.html` and the other kinds)
//! give the declaration, fields, variants, members, impls and docs; module pages give the module
//! and its re-exports. Types are resolved through the page's links (`title` gives the item's path),
//! so origin and target match the JSON path where the page links to the item. Trait impls become
//! `implements` supertypes as in JSON. Auto-trait and blanket impls are listed by name in
//! `ext["auto_traits"]` and `ext["blanket_impls"]`. The root's `ext["html_gaps"]` lists what the
//! HTML cannot give (doc(hidden), derive markers, impls of local traits for foreign types, cfg
//! features beyond the rendered note, `as _` re-exports). Pages are read by their rustdoc
//! `generator` meta tag, so `all.html`, `help.html` and the source pages are skipped.
//!
//! JSON input: only `format_version` 61 is accepted; any other value is rejected with an error
//! naming it.
//! The input is read as `serde_json::Value`, so no `rustdoc-types` dependency is needed.
//!
//! # Ids
//! `Symbol::id` is the effective public path from the crate root, spelled `crate::module::Item`.
//! Rustdoc item ids never appear in output. The public path set is computed by walking the
//! module tree from the root and following `pub use` items (renames, module re-exports and
//! globs, with explicit names shadowing glob names). An item reachable under several paths gets
//! one symbol: the path matching its definition path when that is public, otherwise the
//! shortest one (then lexicographically smallest). The other paths are listed in
//! `ext["reexported_as"]`. Members use their own separators so that a field and a getter of the
//! same name cannot collide: fields `Type.field` (tuple fields `Type.0`), enum variants
//! `Enum::Variant` (their fields `Enum::Variant.field`), methods, associated consts and trait
//! items `Type::name`, macros `path!`. If two symbols still share an id, the later ones get a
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
//! `static`, `mut`, `auto`, `non_exhaustive`. Annotations: `non_exhaustive`, `repr(..)`,
//! `must_use` (reason in `ext["must_use_reason"]`), `macro_export`, `no_mangle`,
//! `export_name = ".."`, `link_section = ".."`, `target_feature(enable = "..")`. Attributes the
//! format only carries as opaque text go to `ext["attrs_other"]`.
//!
//! # Generics
//! `type_params` hold declared type, lifetime (name starts with `'`) and const parameters.
//! Const parameter types are in `ext["const_params"]`. Where-clauses on a declared parameter
//! are merged into its `bounds`; every other predicate is rendered into `ext["where"]`.
//! Synthetic parameters created by `impl Trait` arguments are not listed (the type appears in
//! the parameter instead). Members of impl blocks carry `ext["impl_generics"]`,
//! `ext["impl_where"]` and `ext["impl_for"]`, since the impl's bounds gate the member.
//!
//! # Signatures
//! `self` is not a parameter; the receiver is `ext["self_receiver"] = {kind, text}` with kind
//! `value`, `ref`, `ref_mut` or `typed`. A unit return is `returns: None`. `throws` is empty.
//!
//! # Impls
//! Trait impls become `implements` (or `not_implements` for negative impls) supertypes on the
//! implementing symbol, with details (impl generics, where-clauses, derive marker, associated
//! items) in `ext["trait_impls"]`. Inherent impl members are emitted as members of the type.
//! Impls whose self type is not a reachable local item become `Extension` symbols with id
//! `impl Trait for Type`. Dropped: impls with `is_synthetic` (auto traits) or `blanket_impl`,
//! all items of foreign crates found in the index, and function-body-level details.
//!
//! # Other
//! Visibility: `public`, or `default` (inherited: variants, trait items) maps to `Public`;
//! `crate` and `restricted` map to `Internal`. Non-public items in the dump (produced with
//! `--document-private-items`) that no public path reaches are emitted under their definition
//! path (`crate::module::Item`), so public signatures that name them resolve. `internal` is set for
//! `__`-prefixed names and
//! unstable items. `doc(hidden)` items are not in the input at all. Public items that no public
//! path reaches (private-in-public) are listed in `Snapshot::unresolved`, as is anything else
//! the adapter cannot map. TypeRef origin is `TypeParam` for generic parameters in scope (lifetimes
//! are not types and keep no origin), `Internal` for the analysed crate (also for a local item
//! the dump leaves out of `paths`, with no `target`), `Builtin` for `std`/`core`/`alloc`,
//! `External` for other crates; `target` is the public id for internal types and the full path
//! (`core::option::Option`) otherwise. `target`, `paths` and
//! `external_crates` are stored on the crate root (`ext["rustdoc_target"]` ...); every item is kept
//! as
//! written in `ext["rustdoc_item"]`, items no symbol stores in the root's
//! `ext["rustdoc_index_unstored"]`. Output is sorted by id.

mod html;
mod json;
pub mod parser;
pub mod rules;

pub use parser::{adapt, adapt_html};
