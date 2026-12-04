//! DocC HTML input: rendered documentation pages, read into typed symbol graphs in the shapes the
//! converter reads, and the facts those pages cannot give.

mod badges;
mod breadcrumb;
mod declaration;
mod dialect;
mod doc_path;
mod element;
mod eyebrow;
mod finish;
mod fragment;
mod generics;
mod graphs;
mod links;
mod page_symbol;
mod prose;
mod relationships;
mod requirement;
mod supertype;
mod swift_sig;
mod symbol_page;
mod url_key;

pub(crate) use finish::Finish;
pub(crate) use graphs::Graphs;
