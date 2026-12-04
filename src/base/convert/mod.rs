//! Shared, object-oriented conversion core that every language adapter builds its snapshot with.
//!
//! Each language converts its own page model into the shared [`Snapshot`](crate::model::Snapshot)
//! model. The jobs every converter repeats are the same in all of them, so they live here as types
//! with behaviour on their own methods. A language keeps only the rules that are specific to it:
//!
//! - [`TypeSyntax`] reads type text (generic brackets, array suffix, nullable marker, name
//!   separator, builtin and standard-library names) into a [`TypeRef`](crate::model::TypeRef).
//! - [`Names`] holds the ids a snapshot declares, resolves a written name to one of them, and tells
//!   a name of the analysed package from one of a dependency.
//! - [`Scope`] holds the type parameters in reach of a position and marks references to them.
//! - [`Ext`] writes the typed `Symbol.ext` entries, so no language hand-builds JSON for them.
//! - [`SnapshotBuilder`] collects symbols and notes, suffixes duplicate ids, sorts and deduplicates
//!   them, and builds the [`Snapshot`](crate::model::Snapshot).
//!
//! The languages each type replaces are listed in the rustdoc of that type.

pub mod ext;
pub mod names;
pub mod scope;
pub mod snapshot_builder;
pub mod type_syntax;

pub use ext::Ext;
pub use names::Names;
pub use scope::Scope;
pub use snapshot_builder::SnapshotBuilder;
pub use type_syntax::TypeSyntax;
