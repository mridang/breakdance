//! The .NET language adapter: turns DocFX HTML pages (`docfx build`, one `api/*.html` page per
//! type) into snapshots, and exposes the .NET rules. `parsers::docfx::page` describes a type page
//! as a spec and reads it through views, `decl` reads C# declaration text, `types` reads type
//! names, and `convert` builds the snapshot.
//!
//! Decisions:
//! - Ids are built from the CLR names in each `data-uid`. Types use their uid (generic arity as
//!   `` `N ``, nested types dot-joined). Members use `Type#Name(paramTypes)`, `Type#.ctor(...)`
//!   for constructors, ``Name``N`` for generic methods and `->Return` on `op_Implicit` and
//!   `op_Explicit`. Positional references in a uid (`` `0 ``, ``` ``0 ```) become the type's or
//!   the method's own parameter names. By-reference parameters are prefixed `ref `, `out ` or
//!   `in `.
//! - Visibility, modifiers, attributes, constant and default values, enum underlying types and
//!   generic constraints are read from the C# declaration text. A declaration with no access
//!   keyword takes the C# default, and `ext.default_visibility` records that. Visibility is the
//!   effective one: never wider than the containing type's, and a `protected` member of a sealed
//!   or static type is `internal`. The raw keyword is kept in `ext.accessibility`.
//! - Nullability: a `?` gives annotated, and a reference type without one under
//!   `NullableContext(1)` gives not-annotated; anything else is unknown.
//! - `Obsolete` gives `deprecated` (`error: true` is a removal) and `EditorBrowsable(Never)` sets
//!   `internal`. Compiler-only attributes are left out of `annotations`.
//! - A delegate's `Invoke` signature goes on the delegate symbol.
//! - HTML has no enum member values (`ext.value_unrendered`), no assembly version, target
//!   framework or reference list, and no typed attribute arguments; one note records this.

/// Builds the snapshot from the type pages.
mod convert;
/// C# declaration text: keywords, attributes, parameters and what the rest of the text says.
mod decl;
/// The parser entry points: the .NET language parser and the HTML adapter.
pub mod parser;
/// The readers of each documentation generator's HTML, one folder per generator.
mod parsers;
/// The .NET breakage rules, one module per rule family.
pub mod rules;
/// .NET type names as shown, as uids and as CLR text.
mod types;
