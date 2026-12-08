//! One folder per documentation generator whose HTML the Go adapter reads.

/// The gopages layout of the old godoc templates, as static files.
pub(crate) mod gopages;
/// The pkg.go.dev layout that `pkgsite` renders.
pub(crate) mod pkgsite;
