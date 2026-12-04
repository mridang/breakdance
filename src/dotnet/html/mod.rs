//! Reads DocFX HTML type pages into page objects, then into the raw nodes the shared builder reads.
//!
//! `dialect` drives the walk. `class_page` reads one type page through its region objects
//! (`page_header`, `inheritance`, `page_links`, `sections`), and `type_nodes` turns the entries
//! into raw nodes. Typed values (`sig`, `signature`, `param`, `typed`) carry what the pages yield.

pub(crate) mod class_page;
pub(crate) mod cursor;
pub(crate) mod delegate_invoke;
pub(crate) mod dialect;
pub(crate) mod inheritance;
pub(crate) mod keyword;
pub(crate) mod leading_attrs;
pub(crate) mod link_target;
pub(crate) mod links;
pub(crate) mod member_entry;
pub(crate) mod member_node;
pub(crate) mod member_uid;
pub(crate) mod page_header;
pub(crate) mod page_links;
pub(crate) mod param;
pub(crate) mod pending;
pub(crate) mod region;
pub(crate) mod return_text;
pub(crate) mod section_kind;
pub(crate) mod sections;
pub(crate) mod sig;
pub(crate) mod signature;
pub(crate) mod type_body;
pub(crate) mod type_node;
pub(crate) mod type_nodes;
pub(crate) mod type_text;
pub(crate) mod typed;
