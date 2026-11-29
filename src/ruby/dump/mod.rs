//! The JSON shape of the Ruby dump: YARD objects and RBS declarations, read by the converter.

mod rbs;
mod yard;

pub(crate) use rbs::{RDecl, RMember};
pub(crate) use yard::{YAttr, YConst, YMethod, YObj, YParam};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The whole dump, or the objects read from YARD HTML pages (`html` is set there, since pages carry no RBS).
#[derive(Deserialize, Default)]
pub(crate) struct Input {
    pub(crate) format_version: Option<Value>,
    pub(crate) yard_version: Option<String>,
    pub(crate) rbs_version: Option<String>,
    #[serde(default)]
    pub(crate) yard: Vec<YObj>,
    #[serde(default)]
    pub(crate) rbs: Vec<RDecl>,
    #[serde(skip)]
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
