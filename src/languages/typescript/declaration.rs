//! The reads every declaration page shares: the page's own comments, sources aside, declaration
//! signature, overloads, member sections, index signatures and supertypes, plus the description
//! and signature slots a member or overload is read through.

use super::model::{
    DocText, Labels, PageHeader, RelationNote, SignatureEntry, SuperRef, TsSig, page,
};
use super::node::Element;
use super::signature::SigText;
use crate::base::html::Entry;
use crate::model::Location;
use scraper::ElementRef;
use std::iter::once;

/// The page's root element, read for what every declaration page lists.
#[derive(Clone, Copy)]
pub(crate) struct Declaration<'a>(pub(crate) Element<'a>);

impl<'a> Declaration<'a> {
    /// The package title, on the page's link to its package.
    const PACKAGE: &'static str = "a.title";
    /// The doc comment blocks of the page.
    const COMMENTS: &'static str = "div.col-content div.tsd-comment.tsd-typography";
    /// The sources aside of the page.
    const ASIDE: &'static str = "div.col-content aside.tsd-sources";
    /// The declaration signature of the page.
    const SIGNATURE: &'static str = "div.col-content > div.tsd-signature";
    /// The overloads of a function page.
    const OVERLOADS: &'static str = "div.col-content ul.tsd-signatures > li";
    /// The member sections of the page.
    const MEMBERS: &'static str = "section.tsd-member";
    /// The index signatures the page lists.
    const INDEX_SIGNATURES: &'static str = "li.tsd-index-signature";
    /// The hierarchy targets, which name the page's own supertypes.
    const TARGETS: &'static str = "section.tsd-hierarchy span.tsd-hierarchy-target";
    /// The `Extends` and `Implements` panels.
    const PANELS: &'static str = "section.tsd-panel";
    /// The heading of a panel, which names its relation.
    const PANEL_HEADING: &'static str = "h4";
    /// The items of a panel's hierarchy list.
    const PANEL_ITEMS: &'static str = "ul.tsd-hierarchy > li";

    /// The package title, or none when the page has no package link.
    pub(crate) fn package(&self) -> Option<String> {
        self.0.one(Self::PACKAGE).map(|e| e.text())
    }

    /// The page's own doc comment blocks, not a member's.
    pub(crate) fn comments(&self) -> Vec<Element<'a>> {
        self.outside_members(Self::COMMENTS)
    }

    /// The page's own sources aside, not a member's.
    pub(crate) fn aside(&self) -> Option<SourcesAside<'a>> {
        self.outside_members(Self::ASIDE)
            .first()
            .copied()
            .map(SourcesAside)
    }

    /// The matches of `css` that sit outside the member sections.
    fn outside_members(&self, css: &str) -> Vec<Element<'a>> {
        self.0
            .select(css)
            .into_iter()
            .filter(|c| !c.in_member())
            .collect()
    }

    /// The page's declaration signature, the first one outside the member sections.
    pub(crate) fn signature(&self) -> Option<Element<'a>> {
        self.0.one(Self::SIGNATURE)
    }

    /// Each overload of a function page, with the element that holds its description.
    pub(crate) fn overloads(&self) -> Vec<SignatureSlot<'a>> {
        self.0
            .select(Self::OVERLOADS)
            .into_iter()
            .filter_map(|li| {
                li.child("div", Some("tsd-signature"))
                    .map(|sig| SignatureSlot::new(li, sig))
            })
            .collect()
    }

    /// The member sections of the page, in page order.
    pub(crate) fn members(&self) -> Vec<Element<'a>> {
        self.0.select(Self::MEMBERS)
    }

    /// The index signature items the page lists.
    pub(crate) fn index_signatures(&self) -> Vec<Element<'a>> {
        self.0.select(Self::INDEX_SIGNATURES)
    }

    /// The supertypes of the page named `name`, from its hierarchy diagram and its panels, without
    /// duplicates of one relation and text.
    pub(crate) fn supertypes(&self, name: &str) -> Vec<SuperRef> {
        let from_targets = self
            .0
            .select(Self::TARGETS)
            .into_iter()
            .filter(|target| target.text() == name)
            .filter_map(|target| {
                target
                    .node()
                    .parent()
                    .and_then(|n| n.parent())
                    .and_then(|n| n.parent())
                    .and_then(ElementRef::wrap)
                    .map(Element::new)
                    .filter(|li| li.has_class("tsd-hierarchy-item"))
                    .map(|li| SuperRef::read("extends", li))
            });
        let from_panels = self
            .0
            .select(Self::PANELS)
            .into_iter()
            .filter_map(|panel| Self::panel_relation(panel).map(|relation| (panel, relation)))
            .flat_map(|(panel, relation)| {
                panel
                    .select(Self::PANEL_ITEMS)
                    .into_iter()
                    .map(move |li| SuperRef::read(relation, li))
            });
        from_targets
            .chain(from_panels)
            .fold(Vec::new(), |out: Vec<SuperRef>, s| {
                if out
                    .iter()
                    .any(|o| o.relation == s.relation && o.text == s.text)
                {
                    out
                } else {
                    out.into_iter().chain(once(s)).collect()
                }
            })
    }

    /// The panel's relation, named by its heading: `Extends` or `Implements`.
    fn panel_relation(panel: Element) -> Option<&'static str> {
        match panel.one(Self::PANEL_HEADING).map(|e| e.text()).as_deref() {
            Some("Extends") => Some("extends"),
            Some("Implements") => Some("implements"),
            _ => None,
        }
    }

    /// The page's own entry, with its doc comment and location.
    pub(crate) fn page_entry(&self, p: &PageHeader, kind: &'static str) -> Entry<TsSig> {
        let doc = DocText::read(&self.comments(), &p.labels);
        let location = self.aside().and_then(|a| a.location());
        page(kind, p, &doc, location)
    }
}

/// A `aside.tsd-sources` block: the source location and the relation notes of a declaration.
#[derive(Clone, Copy)]
pub(crate) struct SourcesAside<'a>(pub(crate) Element<'a>);

impl<'a> SourcesAside<'a> {
    /// `Defined in index.ts:9` from the items of the aside's lists.
    pub(crate) fn location(&self) -> Option<Location> {
        self.0
            .children_named("ul")
            .into_iter()
            .flat_map(|ul| ul.children_named("li"))
            .find_map(|li| {
                let text = li.text();
                let rest = text.strip_prefix("Defined in ")?;
                let (file, line) = rest.rsplit_once(':')?;
                Some(Location {
                    file: file.trim().replace('\\', "/"),
                    line: line.trim().parse().ok()?,
                })
            })
    }

    /// The relation notes the aside's paragraphs state.
    pub(crate) fn relations(&self) -> Vec<RelationNote> {
        self.0
            .children_named("p")
            .into_iter()
            .filter_map(|p| RelationNote::parse(&p.text()))
            .collect()
    }
}

/// A `div.tsd-description`: the description of one signature, with its comments, labels, aside and
/// parameter defaults.
pub(crate) struct Description<'a>(Element<'a>);

impl<'a> Description<'a> {
    /// Wraps the description block.
    pub(crate) fn new(block: Element<'a>) -> Self {
        Self(block)
    }

    /// Direct `div.tsd-comment` blocks. TypeDoc puts `@deprecated` in a block of its own, after
    /// the Returns heading, so every block is read.
    pub(crate) fn comments(&self) -> Vec<Element<'a>> {
        self.0
            .children_named("div")
            .into_iter()
            .filter(|c| c.has_class("tsd-comment"))
            .collect()
    }

    /// The label tags directly inside the description.
    pub(crate) fn labels(&self) -> Labels {
        Labels::of(self.0)
    }

    /// The sources aside of the description, when it has one.
    pub(crate) fn aside(&self) -> Option<SourcesAside<'a>> {
        self.0.child("aside", Some("tsd-sources")).map(SourcesAside)
    }

    /// `name = value` defaults from the signature's parameter list.
    pub(crate) fn param_defaults(&self) -> Vec<(String, String)> {
        let Some(list) = self
            .0
            .child("div", Some("tsd-parameters"))
            .and_then(|d| d.child("ul", Some("tsd-parameter-list")))
        else {
            return vec![];
        };
        list.children_named("li")
            .into_iter()
            .filter_map(|li| {
                let name = li.one("span.tsd-kind-parameter")?.text();
                let text = li.text();
                let (_, default) = text.split_once(" = ")?;
                Some((name, default.trim().to_string()))
            })
            .collect()
    }
}

/// One signature slot of a member or function page: the element that names the signature and the
/// element that holds its description.
pub(crate) struct SignatureSlot<'a> {
    scope: Element<'a>,
    sig: Element<'a>,
}

impl<'a> SignatureSlot<'a> {
    /// The `tsd-kind-get-signature` class of a getter.
    pub(crate) const GET: &'static str = "tsd-kind-get-signature";
    /// The `tsd-kind-set-signature` class of a setter.
    pub(crate) const SET: &'static str = "tsd-kind-set-signature";
    /// The `tsd-kind-constructor-signature` class of a constructor.
    pub(crate) const CONSTRUCTOR: &'static str = "tsd-kind-constructor-signature";
    /// The `tsd-kind-property` class of a property.
    pub(crate) const PROPERTY: &'static str = "tsd-kind-property";
    /// The `tsd-kind-enum-member` class of an enum member.
    pub(crate) const ENUM_MEMBER: &'static str = "tsd-kind-enum-member";

    /// A slot: `scope` holds the signature's description, `sig` names the signature.
    pub(crate) fn new(scope: Element<'a>, sig: Element<'a>) -> Self {
        Self { scope, sig }
    }

    /// Reads the signature; its description is the scope's `div.tsd-description`, else the scope.
    pub(crate) fn read(&self) -> SignatureEntry {
        let block = self
            .scope
            .child("div", Some("tsd-description"))
            .unwrap_or(self.scope);
        let desc = Description::new(block);
        let text = self.sig.text();
        let by_keyword = match text.split_once(' ').map(|(k, _)| k) {
            Some("get") => Some(Self::GET.to_string()),
            Some("set") => Some(Self::SET.to_string()),
            Some("new") => Some(Self::CONSTRUCTOR.to_string()),
            _ => None,
        };
        let aside = desc.aside();
        SignatureEntry {
            kind: self.kind().or(by_keyword),
            sig: SigText::parse(&text),
            doc: DocText::read(&desc.comments(), &desc.labels()),
            location: aside.and_then(|a| a.location()),
            relations: aside.map(|a| a.relations()).unwrap_or_default(),
            defaults: desc.param_defaults(),
        }
    }

    /// The `tsd-kind-*` class of the signature's name, e.g. `tsd-kind-property`.
    fn kind(&self) -> Option<String> {
        self.sig
            .select("span")
            .into_iter()
            .flat_map(|s| {
                s.node()
                    .value()
                    .classes()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .find(|c| {
                c.starts_with("tsd-kind-")
                    && c != "tsd-kind-parameter"
                    && c != "tsd-kind-type-parameter"
            })
    }
}
