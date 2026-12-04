//! Call signatures of an interface: the lines of its header block that start with `(` or `<`.

use super::element::Element;
use super::object::Object;
use super::page_header::PageHeader;
use super::sig_text::SigText;
use super::ts_sig::TsSig;
use crate::base::html::{Entry, collapse_whitespace};
use crate::model::Visibility;
use scraper::ElementRef;

/// The call signatures of an interface, read from its declaration signature.
pub(crate) struct CallSignatures<'a>(Option<Element<'a>>);

impl<'a> CallSignatures<'a> {
    pub(crate) fn new(header: Option<Element<'a>>) -> Self {
        Self(header)
    }

    /// The header's lines, split at `<br>` and whitespace collapsed.
    fn lines(header: Element) -> Vec<String> {
        let mut lines = vec![String::new()];
        for child in header.node().children() {
            let piece = match (child.value().as_text(), ElementRef::wrap(child)) {
                (Some(t), _) => t.to_string(),
                (None, Some(c)) if c.value().name() == "br" => {
                    lines.push(String::new());
                    continue;
                }
                (None, Some(c)) => c.text().collect::<String>(),
                (None, None) => continue,
            };
            if let Some(line) = lines.last_mut() {
                line.push_str(&piece);
            }
        }
        lines.iter().map(|l| collapse_whitespace(l)).collect()
    }

    /// One entry per call signature line that parses to a parameter list.
    pub(crate) fn entries(&self, p: &PageHeader) -> Vec<Entry<TsSig>> {
        let Some(header) = self.0 else {
            return vec![];
        };
        let mut out = vec![];
        for line in Self::lines(header) {
            let line = line.trim().trim_end_matches(';').trim();
            if !(line.starts_with('(') || line.starts_with('<')) {
                continue;
            }
            let sig = SigText::parse(&format!("call{line}"));
            if sig.params.is_none() {
                continue;
            }
            let mut e = Object::named(
                "call_signature",
                "()",
                format!("{}#()", p.id),
                vec![],
                TsSig::default(),
            );
            e.sig.sig = sig;
            e.sig.place(Some(p.id.clone()), Visibility::Public, vec![]);
            out.push(e);
        }
        out
    }
}
