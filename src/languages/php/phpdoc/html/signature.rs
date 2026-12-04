//! The `code.phpdocumentor-signature` block of a declaration: its name, the words before the name,
//! its parameters, its types and its default value.

use super::element::Element;
use super::param_list::ParamList;
use super::type_text::TypeText;
use crate::languages::php::input::Parameter;

/// The signature block of one declaration. A declaration may have none.
pub(crate) struct Signature<'a>(Option<Element<'a>>);

impl<'a> Signature<'a> {
    const NAME: &'static str = ".phpdocumentor-signature__name";
    const RESPONSE_TYPE: &'static str = ".phpdocumentor-signature__response_type";
    const TYPE: &'static str = ".phpdocumentor-signature__type";
    const DEFAULT_VALUE: &'static str = ".phpdocumentor-signature__default-value";

    pub(crate) fn new(element: Option<Element<'a>>) -> Self {
        Self(element)
    }

    /// The name element of the signature.
    fn name_element(&self) -> Option<Element<'a>> {
        self.0.as_ref()?.first(Self::NAME)
    }

    /// The name of the declaration as the signature shows it.
    pub(crate) fn name(&self) -> Option<String> {
        self.name_element().map(|n| n.text())
    }

    /// The words of the signature before its name, such as `public static`. The text before the
    /// name element is used, so a name that also occurs in the flag words (a method `a` in
    /// `public static a()`) cannot cut the flags short. Without a name element, all text counts.
    pub(crate) fn words(&self) -> Vec<String> {
        let Some(sig) = self.0.as_ref() else {
            return vec![];
        };
        let name_id = self.name_element().map(|n| n.node().id());
        let mut head = String::new();
        for node in sig.node().descendants() {
            if name_id == Some(node.id()) {
                break;
            }
            if let Some(t) = node.value().as_text() {
                head.push_str(t);
            }
        }
        head.split_whitespace().map(str::to_string).collect()
    }

    /// Whether one of the words before the name is `word`.
    pub(crate) fn has_word(&self, word: &str) -> bool {
        self.words().iter().any(|w| w == word)
    }

    /// The parameters of the signature, in declaration order.
    pub(crate) fn params(&self) -> Vec<Parameter> {
        ParamList::new(self.0).params()
    }

    /// The response type (the return type) the signature shows.
    pub(crate) fn response_type(&self) -> Option<TypeText<'a>> {
        self.type_at(Self::RESPONSE_TYPE)
    }

    /// The property or constant type the signature shows.
    pub(crate) fn type_text(&self) -> Option<TypeText<'a>> {
        self.type_at(Self::TYPE)
    }

    /// The default value of a property or constant, as the page shows it, when there is one.
    pub(crate) fn default_value(&self) -> Option<String> {
        self.0
            .as_ref()?
            .first(Self::DEFAULT_VALUE)
            .map(|d| d.text())
    }

    fn type_at(&self, css: &str) -> Option<TypeText<'a>> {
        self.0.as_ref()?.first(css).map(TypeText::new)
    }
}
