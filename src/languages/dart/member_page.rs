//! A member's own page: it names the owner the member belongs to, and declares the member's source.
use super::model::{DeclSource, Entry, Kind, Sig};
use super::page_kind::Heading;
use super::signature::SourceText;
use crate::base::html::Node;

/// The page of one member. `owner` is the class, mixin, enum or extension the member belongs to,
/// or the library for a top-level member.
pub(crate) struct MemberPage {
    /// The owner the member belongs to.
    owner: String,
    /// The name of the member, without its owner.
    name: String,
    /// The source the page shows for the member.
    source: String,
}

impl MemberPage {
    /// The code block that holds the member's declaration.
    const SOURCE: &'static str = "pre";

    /// Reads the member page of a heading: its owner is named in the description, its name is the
    /// heading without its owner, and its source is the first code block of the page.
    pub(crate) fn read(main: Node<'_>, desc: &str, library: &str, heading: &Heading<'_>) -> Self {
        let owner = desc
            .split(" from Class ")
            .nth(1)
            .or_else(|| desc.split(" from the ").nth(1))
            .and_then(|r| r.split_whitespace().next())
            .unwrap_or(library)
            .to_string();
        let heading_name = heading.name();
        let name = heading_name
            .strip_prefix("operator ")
            .map(str::to_string)
            .unwrap_or_else(|| heading_name.rsplit('.').next().unwrap_or("").to_string());
        let source = main
            .first(Self::SOURCE)
            .map(Node::raw_text)
            .unwrap_or_default();
        Self {
            owner,
            name,
            source,
        }
    }

    /// The source the page declares, as the entry the member is filed with: its annotations and
    /// whether it is a `factory`.
    pub(crate) fn entry(&self) -> Entry {
        let (annotations, factory) = SourceText::new(&self.source).leading_annotations();
        Entry {
            sig: Sig {
                source: Some(DeclSource {
                    owner: self.owner.clone(),
                    annotations,
                    factory,
                }),
                ..Sig::of(Kind::Member)
            },
            ..Kind::Member.entry(&self.name)
        }
    }

    /// The declared source of the member, as the site keys it: its owner, name and source text.
    pub(crate) fn source(&self) -> (String, String, String) {
        (self.owner.clone(), self.name.clone(), self.source.clone())
    }
}
