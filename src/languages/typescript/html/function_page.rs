//! A function page: one entry per overload, or the page's own entry when it lists none.

use super::declaration::Declaration;
use super::element::Element;
use super::object::Object;
use super::page_header::PageHeader;
use super::ts_sig::TsSig;
use crate::base::html::Entry;
use crate::model::Visibility;

/// A function page read through its declaration.
pub(crate) struct FunctionPage<'a>(Declaration<'a>);

impl<'a> FunctionPage<'a> {
    pub(crate) fn new(root: Element<'a>) -> Self {
        Self(Declaration(root))
    }

    /// One entry per overload, placed under the page's owner; the page's own entry otherwise.
    pub(crate) fn entries(&self, p: &PageHeader) -> Vec<Entry<TsSig>> {
        let mut out: Vec<Entry<TsSig>> = self
            .0
            .overloads()
            .iter()
            .map(|slot| {
                let mut e = Object::signature("function", &p.name, p.id.clone(), slot.read());
                e.sig.place(p.parent(), Visibility::Public, vec![]);
                e
            })
            .collect();
        if out.is_empty() {
            out.push(self.0.page_entry(p, "function"));
        }
        out
    }
}
