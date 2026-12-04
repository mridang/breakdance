//! Reads the `dart doc` pages of a package into the typed package the symbol builder reads. Each
//! region of a page is a page object that wraps its node and exposes what it reads; the dialect
//! files what they read as entries, and the site assembles the package.

mod context;
mod decl_header;
mod decl_members;
mod decl_page;
mod dialect;
mod doc;
mod doc_lines;
mod exports;
mod heading;
mod inheritance;
mod libraries;
mod library_page;
mod link;
mod member;
mod member_fill;
mod member_kind;
mod member_page;
mod member_routine;
mod node;
mod page_kind;
mod params;
mod row;
mod signature;
mod site;
mod source_text;
mod summary;
mod type_params;
mod type_text;
mod unlinked;

pub(crate) use site::Site;
