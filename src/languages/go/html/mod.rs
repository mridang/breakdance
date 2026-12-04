//! Reads pkg.go.dev HTML pages into the package specs that the dump types describe.
//!
//! A page is read through page objects: `PackagePage` owns the whole page, `Heading` and
//! `ValueBlock` read one documented object each, and `Context` carries the package a declaration
//! is qualified against. The declaration parsers (`FuncDecl`, `TypeDecl`, `ValueDecl`) turn the
//! text of one declaration into typed specs, and `Declared` gathers them into one package.

mod body;
mod code;
mod context;
mod declared;
mod dialect;
mod field_line;
mod following;
mod func_decl;
mod go_sig;
mod heading;
mod identity;
mod iface_line;
mod links;
mod package_header;
mod package_page;
mod params;
mod qualify;
mod read_object;
mod rendered;
mod signature;
mod type_decl;
mod type_params;
mod value_block;
mod value_decl;
mod value_section;
mod visibility;

pub use package_page::PackagePage;
