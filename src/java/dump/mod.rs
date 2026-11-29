//! The javadoc JSON dump as the Java adapter reads it: the document and its class records.

mod members;
mod types;

pub(crate) use members::{JMember, JParam};
pub(crate) use types::{JType, JTypeParam};

use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Doc {
    pub(crate) format: String,
    #[serde(default)]
    pub(crate) types: Vec<JType>,
}
