//! Reusable HTML reading helpers: pages, nodes and their text, the declarative reader, bracket and
//! signature scanners, docstring and table readers, and whitespace helpers.

mod body;
mod definitions;
mod docs;
mod entry;
mod layout;
mod layout_dialect;
mod node;
mod page;
mod query;
mod reader;
mod scan;
mod signature;
mod source;
mod table;
mod text;

pub mod spec;

pub use docs::Docs;
pub use entry::Entry;
pub use layout::Layout;
pub use layout_dialect::LayoutDialect;
pub use node::{Links, Node};
pub use page::Page;
pub use reader::{Dialect, Reader};
pub use scan::Brackets;
pub use signature::{angle_contents, leading_annotations, parameter_parts, type_parameters};
pub use source::Source;
pub use table::rows;
pub use text::{collapse_whitespace, has_class};
