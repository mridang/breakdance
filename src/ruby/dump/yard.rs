//! The YARD objects of the dump: classes, modules, their constants, attributes and methods.

use super::Tag;
use serde::Deserialize;

#[derive(Deserialize, Default)]
pub(crate) struct YObj {
    pub(crate) kind: Option<String>,
    pub(crate) path: Option<String>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<u64>,
    pub(crate) superclass: Option<String>,
    #[serde(default)]
    pub(crate) includes: Vec<String>,
    #[serde(default)]
    pub(crate) extends: Vec<String>,
    #[serde(default)]
    pub(crate) prepends: Vec<String>,
    pub(crate) docstring: Option<String>,
    #[serde(default)]
    pub(crate) tags: Vec<Tag>,
    #[serde(default)]
    pub(crate) constants: Vec<YConst>,
    #[serde(default)]
    pub(crate) methods: Vec<YMethod>,
    #[serde(default)]
    pub(crate) attributes: Vec<YAttr>,
}

#[derive(Deserialize, Default)]
pub(crate) struct YConst {
    pub(crate) name: String,
    pub(crate) value: Option<String>,
    pub(crate) visibility: Option<String>,
    pub(crate) docstring: Option<String>,
}

#[derive(Deserialize, Default)]
pub(crate) struct YAttr {
    pub(crate) scope: Option<String>,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) read: bool,
    #[serde(default)]
    pub(crate) write: bool,
}

#[derive(Deserialize, Default, Clone)]
pub(crate) struct YParam {
    pub(crate) name: String,
    pub(crate) default: Option<String>,
}

#[derive(Deserialize, Default, Clone)]
pub(crate) struct YMethod {
    pub(crate) name: String,
    pub(crate) scope: Option<String>,
    pub(crate) visibility: Option<String>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<u64>,
    #[serde(default)]
    pub(crate) params: Vec<YParam>,
    pub(crate) alias_of: Option<String>,
    pub(crate) path: Option<String>,
    #[serde(default)]
    pub(crate) attr: bool,
    pub(crate) dynamic: Option<bool>,
    pub(crate) explicit: Option<bool>,
    #[serde(default)]
    pub(crate) deprecated: bool,
    pub(crate) docstring: Option<String>,
    #[serde(default)]
    pub(crate) tags: Vec<Tag>,
}
