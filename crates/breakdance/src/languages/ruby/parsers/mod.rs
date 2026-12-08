//! The readers of each documentation generator's HTML. Each module reads one generator's output
//! into the namespaces that `convert` builds the snapshot from.

/// The reader of RDoc's HTML pages, with its Aliki theme.
pub(super) mod rdoc;
/// The reader of YARD's HTML pages, from `yard doc`.
pub(super) mod yard;
