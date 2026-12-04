//! The objects Ruby's input is read into: the YARD objects of the HTML pages, with the Ruby fields
//! the shared entry has no slot for, and the YARD tags they carry.

mod sig;

pub(crate) use sig::{Access, RbSig, Scope, YParam};

use crate::base::html::Entry;

/// The objects read from YARD HTML pages, with the format and the YARD version the pages name.
/// Pages carry no RBS, so there are no declarations beside the objects.
#[derive(Default)]
pub(crate) struct Input {
    pub(crate) format_version: Option<String>,
    pub(crate) yard_version: Option<String>,
    pub(crate) yard: Vec<Entry<RbSig>>,
    pub(crate) html: bool,
}

/// A YARD tag: its name, the name it applies to, its types and its text.
#[derive(Default, Clone)]
pub(crate) struct Tag {
    pub(crate) tag: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) types: Option<Vec<String>>,
    pub(crate) text: Option<String>,
}
