//! A callable declaration, a method or a namespace-level function. It fills a symbol with what the
//! two share: visibility, modifiers, docs, location, template parameters and the signature.

use super::argument::Argument;
use super::docs::Docs;
use super::element::Element;
use crate::languages::php::convert::ctx::Ctx;
use crate::model::*;

/// One callable element and the path of the file it is in.
pub(crate) struct Callable<'a> {
    file: &'a str,
    element: &'a Element,
}

impl<'a> Callable<'a> {
    pub(crate) fn new(file: &'a str, element: &'a Element) -> Self {
        Self { file, element }
    }

    /// Fills the symbol with what the element says. The caller sets its id, kind, name and parent.
    pub(crate) fn fill(&self, ctx: &Ctx, ns: &str, s: &mut Symbol) {
        let docs = Docs::of(self.element);
        s.visibility = Visibility::from_php(self.element.attr("visibility"));
        s.modifiers.extend(self.modifiers());
        docs.apply(s);
        s.location = self.element.location(self.file);
        s.type_params = TypeParam::from_doc(ctx, docs.doc(), ns);
        s.signature = Some(Signature {
            params: self
                .element
                .all("argument")
                .map(|a| Argument::new(a).param(ctx, ns))
                .collect(),
            returns: docs.return_type(ctx, ns),
            throws: docs.throws(ctx, ns),
        });
    }

    /// The keywords the element carries, in the order static, abstract, final.
    fn modifiers(&self) -> Vec<String> {
        ["static", "abstract", "final"]
            .into_iter()
            .filter(|word| self.element.flag(word))
            .map(String::from)
            .collect()
    }
}
