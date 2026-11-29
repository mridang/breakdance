//! Python adapter: converts a Griffe JSON dump (`griffe dump`) into a [`Snapshot`]. The HTML
//! input ([`parser::adapt_html`]) is the page mkdocstrings-python renders for each module, read into the
//! same dump shape and then handled by the same code.
//!
//! HTML input: what the page gives and what it does not.
//! - Read: module, class, function, method, property and attribute objects, their dotted paths
//!   (heading ids), signatures (names, kinds from the `/` and `*` markers, annotations, defaults,
//!   return types), class bases (the names as written, aliases already resolved by the renderer),
//!   labels (`classmethod`, `staticmethod`, `property`, `class-attribute`, ...), and the docstring
//!   as rendered text. A `self` or `cls` placeholder is put back in front of methods, because the
//!   renderer drops it; the adapter then drops it as it does for the dump.
//! - Not in the page (recorded per symbol in `ext.htmlMissing`): decorators (only the labels the
//!   renderer derives from them), `__all__`/exports, metaclass keywords, source locations, the raw
//!   docstring (rendered text instead), type arguments (annotations stay text), import origins
//!   (names resolve only against builtins and the pages), and re-exported aliases the renderer
//!   does not print. Inherited members are not printed on subclass pages; the adapter materialises
//!   them from the bases, as it does for the dump.
//!
//! Decisions (Griffe does not serialise `is_public`, aliases are not resolved, inherited members
//! are not materialised, deprecation is only a raw decorator):
//! - Ids are dotted Griffe paths (`pkg.mod.Class.method`), built from names only.
//! - Modules map to `Kind::Package`. Submodules are public unless their name is underscore-private;
//!   other members of a module with `__all__` (`exports`) are public iff listed there; without
//!   `__all__` they are public iff not underscore-private (dunders count as public). Imported names
//!   (aliases) not listed in `__all__` are private: `from m import x` and `from m import x as x`
//!   look identical in the dump, so the PEP 484 explicit re-export form cannot be honoured.
//!   A member of a private container is private.
//! - Aliases are chained to their final target inside the dump. An alias is emitted as a symbol
//!   at the alias path with the target's kind and `ext.alias_of`; the target's members are not
//!   copied (they live under the canonical path). Targets outside the dump get `Kind::Other`.
//! - Inherited members are materialised by walking `bases` that resolve inside the dump (DFS in
//!   declaration order, public functions and attributes only) with `ext.inherited_from`.
//! - `@deprecated(...)` (warnings/typing_extensions/`deprecated` package) and the Sphinx
//!   `.. deprecated::` docstring directive populate `deprecated`.
//! - The `self`/`cls` parameter of non-static methods is dropped (it is not part of the call).
//! - Annotation expression trees are printed to text; `args` are filled for subscripts and `|`
//!   unions. `origin` is derived from imports: stdlib/builtins are `Builtin`, names under the
//!   analysed package's root are `Internal` (with `target` only when the dump holds them),
//!   other roots `External`, unresolvable names `Unknown`. A type variable in scope (PEP 695
//!   `type_parameters` of the symbol or an enclosing one, or a module-level `TypeVar`,
//!   `ParamSpec` or `TypeVarTuple` assignment) is `TypeParam` with no `target`.
//! - Overload stubs are collapsed by Griffe: a function decorated `@overload` is reported as
//!   unresolved. Dynamic members are invisible to static analysis.

mod html;
mod json;
/// The Griffe JSON and mkdocstrings HTML readers that build snapshots.
pub mod parser;
/// The Python breaking-change rules.
pub mod rules;

use crate::adapters::InputFormat;
use crate::base::parser::LanguageParser;
use crate::model::Snapshot;
use anyhow::{Result, bail, ensure};

/// The Python implementation of the language parser contract, accepting Griffe JSON or HTML input.
pub struct PythonParser;

impl LanguageParser for PythonParser {
    /// Python accepts Griffe JSON and mkdocstrings-python HTML pages.
    fn formats(&self) -> &'static [InputFormat] {
        &[InputFormat::Json, InputFormat::Html]
    }

    /// Parses one Griffe JSON dump, or one or more HTML pages, into a Python snapshot.
    fn parse(&self, format: InputFormat, inputs: &[&str]) -> Result<Snapshot> {
        ensure!(
            self.formats().contains(&format),
            "python has no {format:?} input"
        );
        match (format, inputs) {
            (InputFormat::Json, [one]) => parser::adapt(one),
            (InputFormat::Json, _) => {
                bail!("python takes exactly one input, got {}", inputs.len())
            }
            _ => parser::adapt_html(inputs),
        }
    }
}
