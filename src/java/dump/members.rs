//! The member records the Java adapter builds from javadoc HTML: a method, field, constant or
//! record component, and a parameter.

use super::member_kind::MemberKind;
use super::modifier::Modifier;
use super::types::JTypeParam;

#[derive(Default)]
pub(crate) struct JParam {
    pub(crate) name: String,
    pub(crate) ty: String,
    pub(crate) annotations: Vec<String>,
}

#[derive(Default)]
pub(crate) struct JMember {
    pub(crate) kind: MemberKind,
    pub(crate) name: String,
    pub(crate) modifiers: Vec<Modifier>,
    pub(crate) annotations: Vec<String>,
    pub(crate) deprecated: bool,
    pub(crate) doc: Option<String>,
    pub(crate) type_parameters: Vec<JTypeParam>,
    pub(crate) return_type: Option<String>,
    pub(crate) var_args: bool,
    pub(crate) default_value: Option<String>,
    pub(crate) parameters: Vec<JParam>,
    pub(crate) throws: Vec<String>,
    pub(crate) ty: Option<String>,
    pub(crate) constant_value: Option<String>,
}
