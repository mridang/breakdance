//! The reader of dartdoc's HTML: the library, class, enum, mixin and extension pages, read into the
//! Dart model that `convert` turns into a snapshot.

/// One member a summary row declares, and the source its own page shows.
pub(crate) mod item;
/// The page spec of a `dart doc` page, and the views over what it reads.
pub(crate) mod page;
/// The pages of one package, and what they say together.
pub(crate) mod site;
