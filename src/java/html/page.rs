//! Reads the javadoc HTML pages into class records, and the constants page they may include.

use super::constants::constants;
use super::dialect::{Decl, Java};
use super::text::sel;
use crate::base::html::{Page, Reader};
use crate::java::dump::JType;
use anyhow::{Result, bail};
use std::collections::BTreeMap;

/// Reads the pages. Returns the class records and whether `constant-values.html` was given.
pub(crate) fn read(pages: &[&str]) -> Result<(Vec<JType>, bool)> {
    let parsed: Vec<Page> = pages.iter().map(|p| Page::parse(p)).collect();
    let mut consts = BTreeMap::new();
    let mut has_constants = false;
    for page in &parsed {
        let root = page.root();
        if root
            .select(&sel("section.constants-summary"))
            .next()
            .is_some()
        {
            has_constants = true;
            constants(root, &mut consts);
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
    Ok((types, has_constants))
}
