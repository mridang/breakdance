//! DocC's archive, read from the render JSON that `data/documentation` keeps for every page: the
//! page's identifier, metadata, hierarchy, declaration, prose and relationships.

/// One render JSON document: a symbol or module page, read into the page model.
pub(crate) mod page;
