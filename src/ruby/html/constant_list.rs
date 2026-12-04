//! A constant list of a YARD page: each constant is a `dt` naming it, followed by a `dd` with its
//! value.

use super::constant::Constant;
use super::element::Element;

/// One `dl.constants` element.
#[derive(Clone, Copy)]
pub(crate) struct ConstantList<'a>(Element<'a>);

impl<'a> ConstantList<'a> {
    /// Wraps a `dl.constants` element.
    pub(crate) fn new(list: Element<'a>) -> Self {
        Self(list)
    }

    /// The constants of the list, in document order. A `dd` takes the constant named by the `dt`
    /// before it; a `dt` that names no constant takes nothing.
    pub(crate) fn constants(&self) -> Vec<Constant> {
        let mut out = vec![];
        let mut pending: Option<Constant> = None;
        for child in self.0.children() {
            match child.tag() {
                "dt" => pending = Constant::from_term(child),
                "dd" => {
                    if let Some(mut constant) = pending.take() {
                        constant.value = child.first("pre").map(|pre| pre.text());
                        out.push(constant);
                    }
                }
                _ => {}
            }
        }
        out
    }
}
