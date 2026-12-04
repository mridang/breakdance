//! One method of a class: its symbol, its kind and its signature.

use super::callable::Callable;
use super::declaration::Declaration;
use super::element::Element;
use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::namespace::Namespace;
use crate::model::*;

/// One method element of a class.
pub(crate) struct Method<'a> {
    class: Declaration<'a>,
    element: &'a Element,
}

impl<'a> Method<'a> {
    pub(crate) fn new(class: Declaration<'a>, element: &'a Element) -> Self {
        Self { class, element }
    }

    /// The symbol of the method, with the id `Class::name()`. A `__construct` is a constructor.
    pub(crate) fn symbol(&self, ctx: &Ctx) -> Symbol {
        let class = self.class.full_name();
        let ns = Namespace::of(&class).as_str();
        let name = self.element.child_text("name");
        let kind = if name == "__construct" {
            Kind::Constructor
        } else {
            Kind::Method
        };
        let mut s = Symbol::new(format!("{class}::{name}()"), kind, name);
        s.parent = Some(class.clone());
        Callable::new(self.class.file(), self.element).fill(ctx, ns, &mut s);
        s
    }
}
