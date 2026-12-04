//! The reader for the pages `javadoc -d` writes. Class pages are recognised by their type
//! signature. Each page object wraps one region of a page and reads its parts; the dialect maps
//! the result into entries.

mod annotations;
mod block;
mod class_heading;
mod class_page;
mod constant_value;
mod constants;
mod constants_page;
mod decl;
mod dialect;
mod doc_section;
mod docs;
mod heritage;
mod javadoc;
mod member_section;
mod member_signature;
mod modifier_list;
mod node;
mod notes;
mod omits;
mod owner;
mod param_list;
mod type_params;
mod type_signature;
mod type_text;

pub(crate) use javadoc::Javadoc;
pub(crate) use omits::Omits;
