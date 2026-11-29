//! Adapter for the `java-api/1` JSON emitted by the external dump, and for the HTML
//! that `javadoc -d` writes ([`adapt_html`]). Both build the same symbols; the HTML input notes what
//! it cannot give in `ext["html_omits"]`.
//!
//! Decisions:
//! - Ids are built from names only: types use the qualified name (`com.x.Outer.Inner`), members
//!   use `Type#name(erasedParamTypes)`, fields/constants/enum constants/record components use
//!   `Type#name`. Generics are stripped from the parameter list so a generic-only change does not
//!   change identity.
//! - Nested types arrive as separate entries; `parent` is the enclosing type (qualified name minus
//!   its last segment) when `nesting` is `MEMBER`.
//! - Visibility is taken from the modifiers: `public`/`protected`/`private` map directly and a
//!   member with no visibility word (package-private) maps to `Internal`. Visibility words are removed from
//!   `modifiers`.
//! - Records map to `Kind::Class` with `ext.java_kind = "record"`; record components map to
//!   `Kind::Property` with `ext.record_component = true`. Enum constants carry `ext.ordinal`.
//! - Implicit supertypes (`Object`, `Enum`, `Record`) are not reported; `permits` goes to `ext`.
//!   A sole `java.lang.Object` type-parameter bound is dropped as implicit.
//! - `static final` fields with a constant value become `Kind::Constant` with `value`.
//! - Annotation element defaults are stored in `value`.
//! - `deprecated` is built from the flag, `@Deprecated(since, forRemoval)` and the `@deprecated`
//!   doc tag (message). `internal` is set for an `@...Internal` annotation or an `@hidden` /
//!   `@internal` doc tag.
//! - Parameter annotations have no slot and go to `ext.param_annotations`; `@Nullable` sets
//!   `TypeRef.nullable`, primitives are non-nullable.
//! - Type origin: a type variable in scope (declared by the symbol, an enclosing type, or the
//!   enclosing method) is `TypeParam` with no `target`; primitives and `java.*`/`jdk.*` are Builtin;
//!   names in the dump are Internal (with `target`); qualified names under the analysed package
//!   that the dump does not list are Internal without `target` (the dump may be a subset); other
//!   qualified names are External; bare names that are not in scope stay Unknown.
//! - Inherited members are NOT flattened (the tool lists declared members only and most supertypes
//!   are external); each type with a non-JDK external supertype is recorded in `unresolved`.
//! - `package` is the longest common package prefix of the top-level types.

mod context;
mod deprecation;
mod field;
mod generics;
mod member;
mod method;
mod modifiers;
mod package;
mod snapshot;
mod type_decl;
mod type_heritage;
mod type_params;
mod type_ref;

pub(crate) use snapshot::adapt_types;
