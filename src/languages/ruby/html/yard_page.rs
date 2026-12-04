//! The whole YARD page: its title names the YARD version, and its heading names the class or module
//! it documents.

use super::class_page::ClassPage;
use super::element::Element;
use super::page_kind::PageKind;
use crate::base::html::Page;
use anyhow::{Result, bail};

/// One parsed page of YARD's default template.
pub(crate) struct YardPage<'a> {
    doc: &'a Page,
}

impl<'a> YardPage<'a> {
    const TITLE: &'static str = "title";
    const HEADING: &'static str = "#content h1";
    const CONTENT: &'static str = "#content";
    const SKIPPED: &'static [&'static str] = &["note"];

    /// Wraps a parsed page.
    pub(crate) fn new(doc: &'a Page) -> Self {
        Self { doc }
    }

    /// The YARD version the title names: the word after `YARD ` in `Class: X (YARD 0.9.45)`.
    pub(crate) fn version(&self) -> Result<Option<String>> {
        let title = self.doc.first_text(Self::TITLE)?;
        Ok(title
            .and_then(|t| t.split("YARD ").nth(1).map(str::to_string))
            .and_then(|v| v.split_whitespace().next().map(str::to_string)))
    }

    /// The class or module the page documents, or none for any other page.
    pub(crate) fn class(&self) -> Result<Option<ClassPage<'a>>> {
        let heading = self.doc.select(Self::HEADING)?.into_iter().next();
        let Some(heading) = heading.map(Element::new) else {
            return Ok(None);
        };
        let Some((kind, name)) = PageKind::from_title(&heading.text_skipping(Self::SKIPPED)) else {
            return Ok(None);
        };
        let content = self.doc.select(Self::CONTENT)?.into_iter().next();
        let Some(content) = content.map(Element::new) else {
            bail!("{name}: no content element");
        };
        Ok(Some(ClassPage::new(kind, name, content)))
    }
}
