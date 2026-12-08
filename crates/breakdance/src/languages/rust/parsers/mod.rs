//! The readers of each documentation generator's HTML. Each module reads one generator's output
//! into the language model that `convert` builds the snapshot from.

/// The reader of rustdoc's HTML pages, from `cargo doc`.
pub(super) mod rustdoc;
