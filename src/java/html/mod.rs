//! The reader for the pages `javadoc -d` writes. Class pages are recognised by their type
//! signature.

mod block;
mod class;
mod constants;
mod detail;
mod dialect;
mod docs;
mod heritage;
mod member;
mod modifiers;
mod names;
mod omits;
mod page;
mod params;
mod split;
mod text;

pub(crate) use omits::omits;
pub(crate) use page::read;
