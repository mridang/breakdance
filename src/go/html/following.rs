//! The blocks that follow a heading: its declaration, the paragraphs of its docstring and any
//! further declaration blocks.

use super::heading::Heading;
use super::links::Links;
use super::rendered::Rendered;
use crate::base::html::has_class;
use scraper::ElementRef;

/// What follows a heading up to the next object: the first declaration block, the docstring
/// paragraphs joined by blank lines, and every later declaration block.
pub struct Following {
    pub decl: Option<String>,
    pub docs: String,
    pub extra: Vec<String>,
}

impl Heading<'_> {
    /// Reads the siblings after the heading in order, recording the links of every block in
    /// `links`. Lists are skipped; any other element ends the run.
    pub fn following(&self, own: &str, links: &mut Links) -> Following {
        let (mut decl, mut docs, mut extra) = (None, vec![], vec![]);
        for sib in self.el.next_siblings().filter_map(ElementRef::wrap) {
            let pre = match sib.value().name() {
                "pre" => Some(sib),
                "div" if has_class(&sib, "Documentation-declaration") => Self::pre_in(sib),
                "p" => {
                    docs.push(Rendered::new(sib).text(own, links));
                    continue;
                }
                "ul" | "ol" => continue,
                _ => break,
            };
            if let Some(pre) = pre {
                let text = Rendered::new(pre).flatten(own, links);
                if decl.is_none() {
                    decl = Some(text);
                } else {
                    extra.push(text);
                }
            }
        }
        Following {
            decl,
            docs: docs.join("\n\n"),
            extra,
        }
    }

    /// The first preformatted block inside a declaration wrapper.
    fn pre_in(wrapper: ElementRef<'_>) -> Option<ElementRef<'_>> {
        wrapper
            .descendants()
            .filter_map(ElementRef::wrap)
            .find(|e| e.value().name() == "pre")
    }
}
