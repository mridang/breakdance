//! The members of one class-like declaration: its methods, properties and constants, in document
//! order. A member inherited from another class is skipped, because the declaring class carries it.

use super::class_constant::ClassConstant;
use super::declaration::Declaration;
use super::method::Method;
use super::property::Property;
use crate::languages::php::convert::ctx::Ctx;
use crate::model::Symbol;

/// The members of one class-like declaration.
pub(crate) struct Members<'a> {
    class: Declaration<'a>,
}

impl<'a> Members<'a> {
    pub(crate) fn new(class: Declaration<'a>) -> Self {
        Self { class }
    }

    /// The symbols of the members that the class declares itself, in document order.
    pub(crate) fn symbols(&self, ctx: &Ctx) -> Vec<Symbol> {
        let class = self.class;
        class
            .element()
            .children()
            .iter()
            .filter(|m| m.child("inherited_from").is_none())
            .filter_map(|m| match m.name() {
                "method" => Some(Method::new(class, m).symbol(ctx)),
                "property" => Some(Property::new(class, m).symbol(ctx)),
                "constant" => Some(ClassConstant::new(class, m).symbol()),
                _ => None,
            })
            .collect()
    }
}
