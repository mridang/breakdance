//! The reader of TypeDoc's HTML: the declaration pages, their comments and the re-exports they
//! list, read into the TypeScript model that `convert` turns into a snapshot.

/// The documentation of a page or a signature: its comment, labels and sources.
pub(crate) mod doc;
/// The page spec of a TypeDoc declaration page, and the views over what it reads.
pub(crate) mod page;
/// The re-exports and renamed exports a page lists as references to a declaration.
pub(crate) mod reference;
