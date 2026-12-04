//! The JSON shape of the Ruby dump: YARD objects and RBS declarations, read by the converter.

mod rbs;
mod sig;

pub(crate) use rbs::{RDecl, RMember};
pub(crate) use sig::{Access, RbSig, Scope, YParam};

use crate::base::html::Entry;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The objects read from YARD HTML pages (`html` is set there, since pages carry
/// no RBS).
#[derive(Default)]
pub(crate) struct Input {
    pub(crate) format_version: Option<Value>,
    pub(crate) yard_version: Option<String>,
    pub(crate) yard: Vec<Entry<RbSig>>,
    pub(crate) rbs: Vec<RDecl>,
    pub(crate) html: bool,
}

/// A YARD tag: its name, the name it applies to, its types and its text.
#[derive(Deserialize, Serialize, Default, Clone)]
pub(crate) struct Tag {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) text: Option<String>,
}
