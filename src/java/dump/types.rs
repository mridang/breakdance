//! The class records the Java adapter builds from javadoc HTML: a type, and the type parameters it
//! declares.

use super::members::JMember;

#[derive(Default)]
pub(crate) struct JTypeParam {
    pub(crate) name: String,
    pub(crate) bounds: Vec<String>,
}

#[derive(Default)]
pub(crate) struct JType {
    pub(crate) kind: String,
    pub(crate) qualified_name: String,
    pub(crate) nesting: String,
    pub(crate) modifiers: Vec<String>,
    pub(crate) annotations: Vec<String>,
    pub(crate) deprecated: bool,
    pub(crate) doc: Option<String>,
    pub(crate) type_parameters: Vec<JTypeParam>,
    pub(crate) superclass: Option<String>,
    pub(crate) interfaces: Vec<String>,
    pub(crate) permits: Vec<String>,
    pub(crate) members: Vec<JMember>,
}
