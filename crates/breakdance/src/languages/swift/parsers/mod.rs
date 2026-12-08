//! The readers of Swift input, one folder per documentation generator.

/// Reads DocC's archive: the render JSON its `data/documentation` tree keeps for every page.
pub(crate) mod docc_archive;
/// Reads DocC's rendered HTML pages.
pub(crate) mod docc_html;
