//! Reusable HTML reading helpers: pages, extraction rules, the declarative reader, text sources and
//! whitespace helpers.

mod body;
mod entry;
mod extract;
mod layout;
mod layout_dialect;
mod page;
mod query;
mod reader;
mod scan;
mod source;
mod text;

pub use entry::Entry;
pub use extract::Extract;
pub use layout::Layout;
pub use layout_dialect::LayoutDialect;
pub use page::Page;
pub use reader::{Dialect, Reader};
pub use scan::Brackets;
pub use source::Source;
pub use text::{collapse_whitespace, has_class};
