//! Reads pkg.go.dev HTML pages into the package specs that the dump types describe.

mod body;
mod constants;
mod declarations;
mod dialect;
mod entries;
mod fields;
mod following;
mod func;
mod header;
mod links;
mod page;
mod params;
mod qualify;
mod scan;
mod signature;
mod types;
mod values;

pub use page::parse_page;
