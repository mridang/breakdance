//! phpDocumentor HTML: the class and function readers, split by the part of the page they read.
//! The readers' helpers are in the submodules.

mod anchors;
mod arith;
mod class;
mod functions;
mod members;
mod method;
mod params;
mod property;
mod select;
mod types;

pub(crate) use class::read_class;
pub(crate) use functions::{has_class_article, has_file_article, read_functions};
