//! The docblock of a node: its description and tags, read into the parsed docblock that sets the
//! symbol's docs, deprecation and internal flag and that the type reads come from.

use super::element::Element;
use super::tag::Tag;
use crate::languages::php::convert::ctx::Ctx;
use crate::languages::php::convert::doc::Doc;
use crate::languages::php::convert::doc_tag::DocTag;
use crate::model::*;

/// The docblock of one node. A node without a docblock element has none.
pub(crate) struct Docs(Option<Doc>);

impl Docs {
    /// The docblock child of the owner. Its long description joins the description after a blank
    /// line.
    pub(crate) fn of(owner: &Element) -> Self {
        let Some(block) = owner.child("docblock") else {
            return Self(None);
        };
        let mut description = block.child_text("description");
        let long = block.child_text("long-description");
        if !long.is_empty() {
            description = format!("{description}\n\n{long}").trim().to_string();
        }
        Self(Some(Doc {
            description,
            tags: block.all("tag").map(|t| Tag::new(t).doc_tag()).collect(),
        }))
    }

    pub(crate) fn doc(&self) -> Option<&Doc> {
        self.0.as_ref()
    }

    fn tags(&self) -> &[DocTag] {
        self.0.as_ref().map_or(&[], |d| d.tags.as_slice())
    }

    /// Sets the description, deprecation and internal flags of a symbol.
    pub(crate) fn apply(&self, s: &mut Symbol) {
        s.deprecated = Deprecation::read(self.doc(), false);
        s.internal = self.tags().iter().any(|t| t.name == "internal");
        s.docs = self
            .doc()
            .map(|d| d.description.clone())
            .filter(|d| !d.is_empty());
    }

    /// The type of the `@var` tag, when it names one.
    pub(crate) fn var_type(&self) -> Option<String> {
        self.tags()
            .iter()
            .find(|t| t.name == "var")
            .map(|t| DocTag::split_type(&t.body).0)
            .filter(|t| !t.is_empty())
    }

    /// The first non-empty type of an `@return` tag, resolved in the namespace.
    pub(crate) fn return_type(&self, ctx: &Ctx, ns: &str) -> Option<TypeRef> {
        self.tags()
            .iter()
            .filter(|t| t.name == "return")
            .map(|t| DocTag::split_type(&t.body).0)
            .find(|t| !t.is_empty())
            .map(|t| ctx.type_ref(&t, false, ns, None))
    }

    /// The types of the `@throws` tags in document order, each one kept once.
    pub(crate) fn throws(&self, ctx: &Ctx, ns: &str) -> Vec<TypeRef> {
        let mut throws: Vec<TypeRef> = vec![];
        for tag in self.tags().iter().filter(|t| t.name == "throws") {
            let (ty, _) = DocTag::split_type(&tag.body);
            if !ty.is_empty() {
                let tr = ctx.type_ref(&ty, false, ns, Some(false));
                if !throws.iter().any(|x| x.text == tr.text) {
                    throws.push(tr);
                }
            }
        }
        throws
    }
}
