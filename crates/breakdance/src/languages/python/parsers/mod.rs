//! The readers, one folder per docs generator. Each reads that generator's HTML into the
//! language-level model the conversion shares.

/// The mkdocstrings-python reader: the module pages mkdocstrings renders for each module.
pub(super) mod mkdocstrings;
/// The pdoc 15 reader: the module pages pdoc renders for each module.
pub(super) mod pdoc;
