//! The open elements while a document is read: the element being filled is on top, and the
//! document node sits at the bottom, where it is never popped.

use super::element::Element;
use anyhow::{Result, bail};

/// The elements open while the reader walks the document.
pub(crate) struct ElementStack(Vec<Element>);

impl ElementStack {
    /// A stack that holds only the document node.
    pub(crate) fn new() -> Self {
        Self(vec![Element::default()])
    }

    /// The element on top of the stack, which receives the text and children read next.
    pub(crate) fn top(&mut self) -> &mut Element {
        self.0
            .last_mut()
            .expect("the document node is never popped")
    }

    pub(crate) fn open(&mut self, element: Element) {
        self.0.push(element);
    }

    /// Closes the element on top and adds it to its parent.
    pub(crate) fn close(&mut self) -> Result<()> {
        if self.0.len() < 2 {
            bail!("phpdoc: XML has a closing tag without an opening tag");
        }
        let closed = self.0.pop().expect("checked above");
        self.top().push_child(closed);
        Ok(())
    }

    /// The document node, once every element has been closed.
    pub(crate) fn finish(mut self) -> Result<Element> {
        if self.0.len() != 1 {
            let open = self.0.last().map_or("", Element::name);
            bail!("phpdoc: XML ends inside <{open}>");
        }
        Ok(self.0.pop().expect("one node left"))
    }
}
