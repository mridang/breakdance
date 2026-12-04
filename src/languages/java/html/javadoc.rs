//! The javadoc pages read as one set: their class records, and whether a constants page came with
//! them.

use super::constants::Constants;
use super::constants_page::ConstantsPage;
use super::decl::Decl;
use super::dialect::Java;
use super::node::Node;
use crate::base::html::{Page, Reader};
use crate::languages::java::dump::JType;
use anyhow::{Result, bail};

/// The class records read from a set of javadoc pages.
pub(crate) struct Javadoc {
    pub(crate) types: Vec<JType>,
    /// Whether one of the pages was `constant-values.html`.
    pub(crate) has_constants: bool,
}

impl Javadoc {
    /// Reads the pages. The constants come first, so a field's value is known when its class is
    /// read. Fails when no page is a class page.
    pub(crate) fn read(pages: &[&str]) -> Result<Self> {
        let parsed: Vec<Page> = pages.iter().map(|p| Page::parse(p)).collect();
        let mut consts = Constants::default();
        let mut has_constants = false;
        for page in &parsed {
            let constants = ConstantsPage::new(Node::new(page.root()));
            if constants.is_page() {
                has_constants = true;
                constants.read_into(&mut consts);
            }
        }
        let reader = Reader {
            dialect: Java { consts },
        };
        let mut types = Vec::new();
        for page in &parsed {
            for entry in reader.objects(page)? {
                let Decl::Type(mut t) = entry.sig else {
                    continue;
                };
                t.members = entry
                    .members
                    .into_iter()
                    .filter_map(|m| match m.sig {
                        Decl::Member(m) => Some(m),
                        Decl::Type(_) => None,
                    })
                    .collect();
                types.push(t);
            }
        }
        if types.is_empty() {
            bail!("no javadoc class pages in the java HTML input");
        }
        Ok(Self {
            types,
            has_constants,
        })
    }
}
