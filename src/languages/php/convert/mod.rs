//! Conversion of the typed PHP input ([`crate::languages::php::input`]) into symbols. The decisions:
//! - Ids are built from names only: `Ns\Cls`, `Ns\Cls::method()`, `Ns\Cls::$prop`,
//!   `Ns\Cls::CONST` (PHP has no overloading, so no parameter list in the id).
//! - A class is listed once per source location, so duplicate class names are collapsed (first
//!   wins) and the drop is reported in `unresolved`.
//! - Docblocks are parsed here: `@internal` sets `internal`, `@deprecated` (and the page's
//!   deprecated label) sets `deprecated`, `@throws` fills `signature.throws`. Docblock
//!   `@param`/`@return`/`@var` types (generics such as `array<string, string>`) go to `ext`
//!   (`param_doc_types`, `return_doc_type`, `doc_type`) because the native type stays the
//!   contract; docs text keeps the description only.
//! - Constants and property defaults are kept as PHP source text in `value`.
//! - `TypeRef.origin`: scalars and pseudo-types are Builtin; classes found in the input are
//!   Internal (with `target`); names under the package root that the input lacks (the input may
//!   be a subset) are Internal without `target`; global-namespace names and a list of well-known
//!   stdlib classes
//!   are Builtin; short relative names the input cannot place (unresolved `use` imports) stay
//!   Unknown; the rest are External. Relative docblock names are resolved against the declaring
//!   namespace only.
//! - Generic type parameters in scope (`@template` on the class or method, or on the enclosing
//!   class of a member) are `TypeParam` with no `target`, including inside `args` and the docblock
//!   `ext` types.
//! - The package name is the longest common namespace prefix of all classes.
//! - Each type owns its conversion: an input type converts itself (`impl Class`, `impl Method`),
//!   and `ext` values are built only through [`ext::Ext`].

pub(crate) mod class;
pub(crate) mod class_const;
pub(crate) mod ctx;
pub(crate) mod declaration;
pub(crate) mod deprecation;
pub(crate) mod depth_split;
pub(crate) mod doc;
pub(crate) mod doc_tag;
pub(crate) mod ext;
pub(crate) mod literal;
pub(crate) mod method;
pub(crate) mod method_docs;
pub(crate) mod names;
pub(crate) mod namespace;
pub(crate) mod parameter;
pub(crate) mod prop;
pub(crate) mod scope;
pub(crate) mod snapshot;
pub(crate) mod ty;
pub(crate) mod type_expr;
pub(crate) mod type_param;
pub(crate) mod visibility;
