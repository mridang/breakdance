//! One DocFX type page: its `article`, read into a type entry.

use super::inheritance::Inheritance;
use super::page_header::PageHeader;
use super::page_links::PageLinks;
use super::region::Region;
use super::sections::Sections;
use super::sig::{Item, Sig};
use crate::base::html::{Entry, Page};

/// The article of a type page, which holds its header, sections and links.
pub(crate) struct ClassPage<'a> {
    article: Region<'a>,
}

impl<'a> ClassPage<'a> {
    const ARTICLE: &'static str = "article.content";
    const TITLE: &'static str = "h1";

    /// The page's article, when the page has one.
    pub(crate) fn find(page: &'a Page) -> Option<Self> {
        let article = *page.select(Self::ARTICLE).ok()?.first()?;
        Some(Self {
            article: Region(article),
        })
    }

    /// The type entry, or `None` when the page is not a class, struct, interface, enum or
    /// delegate page.
    pub(crate) fn entry(&self) -> Option<Item> {
        let uid = self.article.attr("data-uid")?.to_string();
        let title = self.article.first(Self::TITLE).map(Region)?.text();
        let kind = match title.split_once(' ').map_or(title.as_str(), |(k, _)| k) {
            "Class" => "class",
            "Struct" => "struct",
            "Interface" => "interface",
            "Enum" => "enum",
            "Delegate" => "delegate",
            _ => return None,
        };
        let links = PageLinks::new(self.article).read(&uid);
        let header = PageHeader::new(self.article);
        let inheritance = Inheritance::new(self.article);
        let body = Sections::new(self.article).read();
        let sig = Sig {
            uid: Some(uid.clone()),
            decl: body.decl,
            tparams: body.tparams,
            namespace: header.namespace(),
            assembly: header.assembly(),
            implements: inheritance.implements(&links),
            links,
        };
        let mut e = Entry::new(kind, uid, vec![], sig);
        e.bases = inheritance.bases(&e.sig.links);
        e.docs = Some(body.docs);
        e.members = body.members;
        Some(e)
    }
}
