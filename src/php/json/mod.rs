//! PHP adapter: converts the roave/better-reflection emitter JSON
//! into the shared [`Snapshot`].
//!
//! The BetterReflection JSON reader. Decisions:
//! - Ids are built from names only: `Ns\Cls`, `Ns\Cls::method()`, `Ns\Cls::$prop`, `Ns\Cls::CONST`
//!   (PHP has no overloading, so no parameter list in the id; enum cases share the `::NAME` form).
//! - The emitter lists a class once per source location, so duplicate class names are collapsed
//!   (first wins) and the drop is reported in `unresolved`.
//! - Docblocks are parsed here: `@internal` sets `internal`, `@deprecated` (and a native
//!   `#[Deprecated]` attribute or the emitter's `deprecated` flag) sets `deprecated`, `@throws`
//!   fills `signature.throws`. Docblock `@param`/`@return`/`@var` types (generics such as
//!   `array<string, string>`) go to `ext` (`param_doc_types`, `return_doc_type`, `doc_type`)
//!   because the native type stays the contract; docs text keeps the description only.
//! - Enum cases become `EnumCase` symbols (value as PHP source text); the enum's backing type is
//!   the symbol `ty`. Synthetic enum methods (`cases`, `from`, `tryFrom`) are kept (they are public
//!   API) and flagged with `ext.synthetic`.
//! - Interface `extends` lists arrive in `implements`; they are emitted with relation `extends`.
//!   Traits are `uses` supertypes. Trait members are not merged (the tool does not do it) and this
//!   is recorded in `unresolved`. Namespace-level functions arrive in `functions` and become
//!   `Function` symbols; namespace-level constants are never emitted and are recorded in
//!   `unresolved`.
//! - `TypeRef.origin`: scalars and pseudo-types are Builtin; classes found in the dump are Internal
//!   (with `target`); names under the package root that the dump lacks (the dump may be a subset)
//!   are Internal without `target`; global-namespace names and a list of well-known stdlib classes
//!   are Builtin; short relative names the input cannot place (unresolved `use` imports) stay
//!   Unknown; the rest are External. Relative docblock names are resolved against the declaring
//!   namespace only.
//! - Generic type parameters in scope (`@template` on the class or method, or on the enclosing
//!   class of a member) are `TypeParam` with no `target`, including inside `args` and the docblock
//!   `ext` types.
//! - The package name is the longest common namespace prefix of all classes.

pub(crate) mod attrs;
pub(crate) mod base;
pub(crate) mod callable;
pub(crate) mod callable_docs;
pub(crate) mod callable_params;
pub(crate) mod callables;
pub(crate) mod class;
pub(crate) mod class_kind;
pub(crate) mod class_members;
pub(crate) mod ctx;
pub(crate) mod ctx_type;
pub(crate) mod deprecation;
pub(crate) mod doc;
pub(crate) mod ext;
pub(crate) mod input;
pub(crate) mod literal;
pub(crate) mod marks;
pub(crate) mod members;
pub(crate) mod names;
pub(crate) mod namespace;
pub(crate) mod properties;
pub(crate) mod templates;
pub(crate) mod text;
