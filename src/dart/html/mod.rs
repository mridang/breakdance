//! Reads the `dart doc` page layout into the dump format the JSON adapter reads: the library page,
//! one page per declaration and the member pages.

mod annotations;
mod assemble;
mod attach;
mod classify;
mod context;
mod decl;
mod decl_members;
mod declared;
mod dialect;
mod dom;
mod dump;
mod entries;
mod exports;
mod inheritance;
mod keywords;
mod libraries;
mod library;
mod member;
mod member_fill;
mod member_kind;
mod member_routine;
mod notes;
mod page;
mod pages;
mod params;
mod referenced;
mod render;
mod render_decl;
mod sig;
mod summary;
mod typeparams;
mod types;

pub(crate) use dump::dump;
