//! The readers of each documentation generator's HTML. Each module reads one generator's output
//! into the language model that `convert` builds the snapshot from.

/// The reader of DocFX's HTML type pages, from `docfx build`.
pub(super) mod docfx;
