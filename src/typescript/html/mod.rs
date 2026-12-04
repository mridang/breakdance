//! TypeDoc HTML reading: the page model, the DOM helpers, the signature text parser and the
//! per-page builders.

use super::*;
use crate::base::html::{Entry, Page, Reader, Source, collapse_whitespace};

mod constants;
mod convert;
mod ctx;
mod dialect;
mod doc;
mod dom;
mod entry;
mod location;
mod model;
mod page;
mod read;
mod relations;
mod signature;
mod split;
mod tparams;

pub(crate) use constants::*;
pub(crate) use convert::*;
pub(crate) use dialect::*;
pub(crate) use doc::*;
pub(crate) use dom::*;
pub(crate) use entry::*;
pub(crate) use location::*;
pub(crate) use model::*;
pub(crate) use page::*;
pub(crate) use read::*;
pub(crate) use relations::*;
pub(crate) use signature::*;
pub(crate) use split::*;
pub(crate) use tparams::*;
