//! The supertypes a declaration page lists: its superclass, implemented types, mixins and `on`
//! constraints.

use super::context::Context;
use super::decl_page::DeclPage;
use super::node::Node;
use super::type_text::TypeText;
use crate::base::html::Entry;
use crate::languages::dart::package::Sig;

impl<'a> DeclPage<'a> {
    /// Adds the supertypes of the declaration: `implements`, `mixins` and `on`, and `extends`. The
    /// `Inheritance` chain runs from `Object` down to the type, so the entry before the last one is
    /// the superclass.
    pub(super) fn inherit(&self, e: &mut Entry<Sig>, cx: &mut Context) {
        for dt in self.node().select("dt") {
            if dt.attr("id").is_some() {
                continue;
            }
            let Some(dd) = dt.next_sibling_named("dd") else {
                continue;
            };
            match dt.read().as_str() {
                "Implemented types" => e.sig.supers.implements.extend(list(dd, cx)),
                "Mixed in types" => e.sig.supers.mixins.extend(list(dd, cx)),
                "Superclass constraints" => e.sig.supers.on.extend(list(dd, cx)),
                "Inheritance" => {
                    let items = list(dd, cx);
                    if items.len() >= 3 && e.sig.supers.extends.is_none() {
                        e.sig.supers.extends = Some(items[items.len() - 2].clone());
                    }
                }
                _ => {}
            }
        }
    }
}

/// The types a description list names, one per item.
fn list(dd: Node<'_>, cx: &mut Context) -> Vec<String> {
    dd.select("li")
        .into_iter()
        .map(|l| TypeText::new(l).read(cx))
        .collect()
}
