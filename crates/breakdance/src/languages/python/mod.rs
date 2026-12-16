//! Python adapter: converts the HTML page each docs generator renders for each module into a
//! [`Snapshot`] ([`parser::adapt_html`]). The generator is read from the page (`parser::Generator`)
//! and its reader in `parsers/` fills the typed objects (`model`). `module_tree` places the modules
//! under their dotted paths, and `convert` turns the objects into symbols, whichever generator
//! wrote them.
//!
//! mkdocstrings-python (`parsers/mkdocstrings`), the reader's input: the layout in `dialect`, one
//! page kind at a time (`module_page`), and what the page gives and what it does not.
//! - Read: module, class, function, method, property and attribute objects, their dotted paths
//!   (heading ids), signatures (names, kinds from the `/` and `*` markers, annotations, defaults,
//!   return types), class bases (the names as written, aliases already resolved by the renderer),
//!   labels (`classmethod`, `staticmethod`, `property`, `class-attribute`, ...), and the docstring
//!   as rendered text. A `self` or `cls` placeholder is put back in front of methods, because the
//!   renderer drops it; the adapter then drops it.
//! - Locations: a class's or function's source block (`show_source`, on by default) names its
//!   file and, when its lines are numbered, its first line (Pygments numbers them; a site built
//!   without it has no lines). Modules and attributes have no source block: a class attribute or
//!   property takes the line that declares it in its class's numbered block, a member takes its container's file, and a module the file its dotted path gives
//!   (`a/b.py`, or `a/b/__init__.py` for a top-level module or one holding modules), marked
//!   `ext["location.derived"]` unless a member's source block names a file ending with it.
//! - Not in the page (recorded per symbol in `ext.htmlMissing`): decorators (only the labels the
//!   renderer derives from them), `__all__`/exports, metaclass keywords, the source text, the raw
//!   docstring (rendered text instead), type arguments (annotations stay text), import origins
//!   (names resolve only against builtins and the pages), and re-exported aliases the renderer
//!   does not print. Inherited members are not printed on subclass pages; the adapter materialises
//!   them from the bases.
//!
//! Decisions (a rendered page carries less than a Griffe dump, so each rule follows the page):
//! - Ids are dotted paths (`pkg.mod.Class.method`), built from names only.
//! - Modules map to `Kind::Package`. A member is public when its container is and its name is not
//!   underscore-private (dunders count as public). `__all__` is text on the page, so it is not read
//!   as a list: the object is kept whole under `ext.__all__` and changes no visibility.
//! - Imports are not on the page, so a name resolves only to a member of the module it is used
//!   in. `origin` is `Internal` for names of the analysed package (with `target` only when the
//!   page holds the object), `Builtin` for builtins and standard-library names, and `Unknown` for
//!   the rest. Annotations are text: `args` stay empty and no name is a type variable.
//! - Inherited members are materialised by walking the bases that name a class on the pages (DFS
//!   in declaration order, public functions and attributes only) with `ext.inherited_from`.
//! - The Sphinx `.. deprecated::` docstring directive populates `deprecated`. Decorators are not
//!   on the page, so `@deprecated(...)` cannot.
//! - The first parameter of a non-static method is dropped (it is not part of the call).
//! - Overload sets are not reported, because decorators are not on the page. Dynamic members are
//!   invisible to static analysis.

/// Builds the snapshot from the typed objects the page readers produce.
mod convert;
/// The `ext` JSON of a symbol: the single place that builds it.
mod ext;
/// Numbered source lines a page prints, and the lines that declare names in them.
mod listing;
/// The typed page model the readers and the conversion share.
mod model;
/// The module tree the module entries of any generator form, placed under their dotted paths.
mod module_tree;
/// The parser entry points: the Python language parser, the generator that wrote a page, and the
/// dispatch to that generator's reader.
pub mod parser;
/// One reader per docs generator, each in its own folder.
mod parsers;
pub use parser::PythonParser;
/// The Python breaking-change rules.
pub mod rules;
/// Signature text parsing: callables, attributes and parameters.
mod signature;
