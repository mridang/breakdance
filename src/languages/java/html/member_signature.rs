//! The `div.member-signature` of a declared member: its name, modifiers, type, parameters and
//! exceptions as the signature prints them.

use super::annotations::Annotations;
use super::modifier_list::ModifierList;
use super::node::Node;
use super::param_list::ParamList;
use super::type_params::TypeParams;
use super::type_text::TypeText;
use crate::base::html::collapse_whitespace;
use crate::languages::java::dump::{JParam, JTypeParam};

/// The signature block of a member.
#[derive(Clone, Copy)]
pub(crate) struct MemberSignature<'a>(Node<'a>);

impl<'a> MemberSignature<'a> {
    const NAME: &'static str = "span.element-name";
    const MODIFIERS: &'static str = "span.modifiers";
    const ANNOTATIONS: &'static str = "span.annotations";
    const TYPE_PARAMETERS: &'static str = "span.type-parameters";
    const RETURN_TYPE: &'static str = "span.return-type";
    const PARAMETERS: &'static str = "span.parameters";
    const EXCEPTIONS: &'static str = "span.exceptions";

    pub(crate) fn new(node: Node<'a>) -> Self {
        Self(node)
    }

    /// The name, or nothing when the signature has no name element.
    pub(crate) fn name(self) -> String {
        self.0.first(Self::NAME).map(Node::text).unwrap_or_default()
    }

    /// The modifiers the signature prints.
    pub(crate) fn modifiers(self) -> ModifierList {
        self.0
            .first(Self::MODIFIERS)
            .map(|m| ModifierList::parse(&m.text()))
            .unwrap_or_default()
    }

    /// The annotations the signature prints.
    pub(crate) fn annotations(self) -> Vec<String> {
        self.0
            .first(Self::ANNOTATIONS)
            .map(|a| {
                let text = collapse_whitespace(&a.qualified_text());
                Annotations::take(text.trim()).0
            })
            .unwrap_or_default()
    }

    /// The type parameters the signature declares.
    pub(crate) fn type_parameters(self) -> Vec<JTypeParam> {
        self.0
            .first(Self::TYPE_PARAMETERS)
            .map(|t| TypeParams::of_name(&collapse_whitespace(&t.qualified_text())).into_vec())
            .unwrap_or_default()
    }

    /// The declared result type, when the signature prints one.
    pub(crate) fn return_type(self) -> Option<String> {
        self.0
            .first(Self::RETURN_TYPE)
            .map(|r| TypeText::normalize(&r.qualified_text()))
    }

    /// The parameters, and whether the last one is variadic.
    pub(crate) fn parameters(self) -> (Vec<JParam>, bool) {
        self.0
            .first(Self::PARAMETERS)
            .map(|p| {
                let text = collapse_whitespace(&p.qualified_text());
                let inner = text
                    .strip_prefix('(')
                    .and_then(|x| x.strip_suffix(')'))
                    .unwrap_or(text.as_str());
                let list = ParamList::parse(inner);
                (list.params, list.variadic)
            })
            .unwrap_or_default()
    }

    /// The exception types the signature prints after `throws`.
    pub(crate) fn exceptions(self) -> Vec<String> {
        self.0
            .first(Self::EXCEPTIONS)
            .map(|x| {
                TypeText::split_outside(&collapse_whitespace(&x.qualified_text()), ',')
                    .iter()
                    .map(|t| TypeText::normalize(t))
                    .collect()
            })
            .unwrap_or_default()
    }
}
