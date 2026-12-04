//! One property of a class: its visibility, docs, location, type from `@var` and default value.

use super::declaration::Declaration;
use super::docs::Docs;
use super::element::Element;
use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::namespace::Namespace;
use crate::model::*;

/// One property element of a class.
pub(crate) struct Property<'a> {
    class: Declaration<'a>,
    element: &'a Element,
}

impl<'a> Property<'a> {
    pub(crate) fn new(class: Declaration<'a>, element: &'a Element) -> Self {
        Self { class, element }
    }

    /// The symbol of the property, with the id `Class::$name`.
    pub(crate) fn symbol(&self, ctx: &Ctx) -> Symbol {
        let class = self.class.full_name();
        let ns = Namespace::of(&class).as_str();
        let name = self.element.child_text("name");
        let docs = Docs::of(self.element);
        let mut s = Symbol::new(format!("{class}::${name}"), Kind::Property, name);
        s.parent = Some(class.clone());
        s.visibility = Visibility::from_php(self.element.attr("visibility"));
        docs.apply(&mut s);
        s.location = self.element.location(self.class.file());
        s.ty = docs.var_type().map(|t| ctx.type_ref(&t, false, ns, None));
        s.value = self
            .element
            .child("default")
            .map(|d| d.trimmed_text().to_string())
            .filter(|d| !d.is_empty());
        s
    }
}
