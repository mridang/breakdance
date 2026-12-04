//! The fields of a struct or union page: each `span.structfield` with its `name: Type` in a code
//! element.

use super::draft::Draft;
use super::node::{Node, Skip};
use super::scope::Scope;
use super::text::Text;
use crate::model::{Kind, Symbol, Visibility};

/// The page's root, read for its struct and union fields.
pub(crate) struct FieldList<'a>(pub(crate) Node<'a>);

impl FieldList<'_> {
    const FIELD: &'static str = "span.structfield";
    const CODE: &'static str = "code";

    /// One field per `span.structfield` that has a code element, in document order.
    pub(crate) fn fields(&self, sc: &Scope<'_>, path: &str) -> Vec<Draft> {
        let mut out = vec![];
        for s in self.0.select(Self::FIELD) {
            let fname = s
                .attr("id")
                .strip_prefix("structfield.")
                .unwrap_or("")
                .to_string();
            let Some(code) = s.first(Self::CODE) else {
                continue;
            };
            let text = code.text(Skip::Chrome);
            let ty = Text(&text).split_colon().map_or(text.clone(), |(_, t)| t);
            let mut f = Symbol::new(format!("{path}.{fname}"), Kind::Field, fname);
            f.parent = Some(path.to_string());
            f.visibility = Visibility::Public;
            f.ty = Some(sc.type_ref(&ty));
            f.docs = s.docblock();
            f.deprecated = s.deprecated();
            out.push(Draft::new(f));
        }
        out
    }
}
