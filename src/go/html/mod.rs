//! Reads pkg.go.dev HTML pages into the same package specs that the JSON dump produces.

mod body;
mod constants;
mod declarations;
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
