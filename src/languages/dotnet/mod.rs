//! Adapter for DocFX HTML (`docfx build`, one `api/*.html` page per type). Pass the type pages of
//! one run; namespace pages, the table of contents and the index are skipped. The pages are read
//! into the same node shape as the raw model records, then go through the same build and rules.
//!
//! Decisions:
//! - Ids are built from the CLR names in each `data-uid`, not from DocFX's display names. Types use
//!   their uid (generic arity as `` `N ``, nested types dot-joined). Members use
//!   `Type#Name(paramTypes)`, `Type#.ctor(...)` for constructors, ``Name``N`` for generic methods
//!   and `->Return` on `op_Implicit`/`op_Explicit`. Positional references in a uid (`` `0 ``,
//!   ``` ``0 ```) become the containing type's or method's own parameter names.
//! - By-reference parameters are prefixed `ref `, `out ` or `in `, read from the C# declaration.
//! - Visibility, modifiers, constant values, default values, enum underlying types and generic
//!   constraints are read from the C# declaration text, after the attribute lines. A declaration
//!   with no access keyword takes the C# default: `public` for interface and enum members,
//!   `internal` for top-level types and `private` for other members. `ext.default_visibility`
//!   records that the default was used.
//! - Visibility is the effective one: a member is never more visible than its containing type,
//!   and a `protected` member of a sealed or static type is reported `internal`. The raw keyword
//!   is kept in `ext.accessibility` when it is not plain `public`.
//! - Nullability: a `?` in the C# text gives annotated. A reference type without `?` under a
//!   `NullableContext(1)` gives not-annotated. Everything else is unknown (`null`). Nullability
//!   nested inside a type argument is not decoded.
//! - Attributes are read from the declaration text. Compiler-only `Nullable`, `NullableContext`
//!   and `CompilerGenerated` attributes are dropped from `annotations`.
//! - `ObsoleteAttribute` gives `deprecated` (`error: true` is `for_removal`).
//!   `EditorBrowsable(Never)` sets `internal`.
//! - HTML has no enum member values (`ext.value_unrendered`), no assembly version, and no typed
//!   attribute arguments: `Obsolete("m", error: true)` is read from its text.
//! - A delegate's `Invoke` signature goes on the delegate symbol.
//! - The HTML carries no assembly version, target framework or reference list; this is
//!   recorded as one informational `unresolved` entry.

/// Converts the page items into raw nodes, then the raw nodes into the snapshot.
mod convert;
/// The single place that writes a symbol's `ext` JSON.
mod ext;
/// The .NET page model: the page items and the raw node records.
mod model;
/// An element of a DocFX page, with the reads the page readers need.
mod node;
/// The DocFX HTML parser, and the `LanguageParser` it implements.
pub mod parser;
/// The .NET breakage rules, one module per rule family.
pub mod rules;
/// Reads C# declaration text and DocFX signatures.
mod signature;
/// Reads one DocFX type page into its type item.
mod type_page;
