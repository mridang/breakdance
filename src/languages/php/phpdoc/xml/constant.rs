//! One namespace-level constant. Its symbol is public and takes its value text from the element.

use super::declaration::Declaration;
use super::docs::Docs;
use crate::model::*;

/// One constant declaration of the project.
pub(crate) struct Constant<'a> {
    declaration: Declaration<'a>,
}

impl<'a> Constant<'a> {
    pub(crate) fn new(declaration: Declaration<'a>) -> Self {
        Self { declaration }
    }

    /// The symbol of the constant, its id being the fully qualified name.
    pub(crate) fn symbol(&self) -> Symbol {
        let element = self.declaration.element();
        let docs = Docs::of(element);
        let mut s = Symbol::new(
            self.declaration.full_name(),
            Kind::Constant,
            self.declaration.short_name(),
        );
        s.visibility = Visibility::Public;
        docs.apply(&mut s);
        s.location = self.declaration.location();
        s.value = Some(element.child_text("value")).filter(|v| !v.is_empty());
        s
    }
}
