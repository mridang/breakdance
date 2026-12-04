//! Reusable HTML reading helpers: pages, extraction rules, text sources and whitespace helpers.

mod extract;
mod page;
mod scan;
mod source;
mod text;

pub use extract::Extract;
pub use page::Page;
pub use scan::Brackets;
pub use source::Source;
pub use text::{collapse_whitespace, has_class};
