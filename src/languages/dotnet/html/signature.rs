//! The signature of a member as its declaration and uid give it: parameters and return type.

use super::links::Links;
use super::param::Param;
use super::return_text::ReturnText;
use super::type_text::TypeText;
use super::typed::Typed;

/// The parameters and the return type of a member; a void or constructor has no return type.
pub(crate) struct Signature {
    pub(crate) params: Vec<Param>,
    pub(crate) returns: Option<Typed>,
}

impl Signature {
    /// The signature of a member of kind `kind`, from the text after its keywords (`rest`).
    pub(crate) fn member(
        uid: &str,
        kind: &str,
        rest: &str,
        links: &Links,
        scope: &[String],
    ) -> Self {
        let returns = ReturnText::new(rest, kind)
            .text()
            .filter(|t| t != "void")
            .map(|t| Typed::read(t, links, scope));
        Self {
            params: Param::list(uid, kind, rest, links, scope),
            returns,
        }
    }

    /// Whether the first parameter is `this`, which makes the member an extension method.
    pub(crate) fn is_extension(&self) -> bool {
        self.params.first().is_some_and(Param::is_this)
    }
}

impl Typed {
    /// A displayed type with its uid resolved through the page's links and scope.
    pub(crate) fn read(text: String, links: &Links, scope: &[String]) -> Self {
        let uid = TypeText::uid(&text, links, scope);
        Self { text, uid }
    }
}
