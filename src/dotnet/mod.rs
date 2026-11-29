//! Adapter for the DocFX raw model (`exportRawModel`), the JSON that `docfx` writes for a built
//! assembly: one `*.raw.json` file per type (its members are nested under `children`), one per
//! namespace and a `toc.raw.json`. Pass every file of one run; namespaces and the table of
//! contents are skipped.
//!
//! Decisions:
//! - Ids are built from the CLR names in each `uid`, not from DocFX's display names. Types use
//!   their uid (generic arity as `` `N ``, nested types dot-joined). Members use
//!   `Type#Name(paramTypes)`, `Type#.ctor(...)` for constructors, ``Name``N`` for generic methods
//!   and `->Return` on `op_Implicit`/`op_Explicit`. Positional references in a uid (`` `0 ``,
//!   ``` ``0 ```) become the containing type's or method's own parameter names.
//! - By-reference parameters are prefixed `ref `, `out ` or `in `. The raw model only marks them
//!   with `@`, so the keyword comes from the C# text in `syntax.content`.
//! - The raw model has no structured visibility, modifiers, constant values, default values,
//!   enum underlying types or generic constraints. They are read from the C# declaration in
//!   `syntax.content`, after the attribute lines. A declaration with no access keyword takes the
//!   C# default: `public` for interface and enum members, `internal` for top-level types and
//!   `private` for other members. `ext.default_visibility` records that the default was used.
//! - Visibility is the effective one: a member is never more visible than its containing type,
//!   and a `protected` member of a sealed or static type is reported `internal`. The raw keyword
//!   is kept in `ext.accessibility` when it is not plain `public`.
//! - Nullability: a `?` in the C# text gives annotated. A reference type without `?` under a
//!   `NullableContext(1)` gives not-annotated. Everything else is unknown (`null`). Nullability
//!   nested inside a type argument is not decoded.
//! - Attributes come from the structured `attributes` list. Compiler-only `Nullable`,
//!   `NullableContext` and `CompilerGenerated` attributes are dropped from `annotations`.
//! - `ObsoleteAttribute` gives `deprecated` (`error: true` is `for_removal`).
//!   `EditorBrowsable(Never)` sets `internal`.
//! - Enum members without `= n` count on from the previous value, as C# does
//!   (`ext.implicit_value`).
//! - A delegate's `Invoke` signature goes on the delegate symbol. Its compiler-generated
//!   `BeginInvoke`, `EndInvoke` and constructor are dropped.
//! - DocFX `implements` lists inherited interfaces too, so the list is flattened
//!   (`ext.interfaces_flattened`). The base type is the last non-`System.Object` entry of
//!   `inheritance`, which DocFX lists root first.
//! - The raw model carries no assembly version, target framework or reference list; this is
//!   recorded as one informational `unresolved` entry.
//! - HTML input (`docfx build`, one `api/*.html` page per type, see [`adapt_html`]) is read into
//!   the same node shape and goes through the same code. Each member heading carries the full
//!   uid in `data-uid`, so parameter type ids come from it exactly. Declarations are the rendered
//!   C# text, so modifiers, attributes (with their `NullableContext`) and constraints are read
//!   the same way. HTML has no enum member values (`ext.value_unrendered`), no assembly version,
//!   and no typed attribute arguments: `Obsolete("m", error: true)` is read from its text.

pub mod parser;
pub mod rules;

mod attrs;
mod build;
mod clr;
mod ctx;
mod html;
mod member;
mod raw;
mod symbol;
mod text;
