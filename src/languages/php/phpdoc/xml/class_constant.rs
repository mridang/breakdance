//! One constant of a class: its visibility, docs, location and value text.

use super::declaration::Declaration;
use super::docs::Docs;
use super::element::Element;
use crate::model::*;

/// One constant element of a class.
pub(crate) struct ClassConstant<'a> {
    class: Declaration<'a>,
    element: &'a Element,
}

impl<'a> ClassConstant<'a> {
    pub(crate) fn new(class: Declaration<'a>, element: &'a Element) -> Self {
        Self { class, element }
    }

    /// The symbol of the constant, with the id `Class::NAME`.
    pub(crate) fn symbol(&self) -> Symbol {
        let class = self.class.full_name();
        let name = self.element.child_text("name");
        let docs = Docs::of(self.element);
        let mut s = Symbol::new(format!("{class}::{name}"), Kind::Constant, name);
        s.parent = Some(class);
        s.visibility = Visibility::from_php(self.element.attr("visibility"));
        docs.apply(&mut s);
        s.location = self.element.location(self.class.file());
        s.value = Some(self.element.child_text("value")).filter(|v| !v.is_empty());
        s
    }
}
