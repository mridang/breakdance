//! DocC HTML input: rendered documentation pages, read into the same symbol graphs the JSON path
//! reads, and the facts those pages cannot give.

mod badges;
mod dialect;
mod dom;
mod finish;
mod fragments;
mod generics;
mod graphs;
mod kind;
mod links;
mod page;
mod prose;
mod sig;

pub(crate) use finish::finish;
pub(crate) use graphs::graphs;
