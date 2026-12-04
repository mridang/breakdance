//! Reads the pages of one `typedoc --html` directory into a TypeScript snapshot.

use super::ctx::HtmlCtx;
use super::dialect::TypeScriptDialect;
use super::scope::Scope;
use crate::base::html::{Page, Reader};
use crate::model::*;
use anyhow::{Result, bail};
use std::collections::HashSet;

/// Turns the HTML pages of a TypeDoc run into a snapshot.
pub(crate) struct HtmlAdapter;

impl HtmlAdapter {
    /// Converts the page texts of `typedoc --html` into a [`Snapshot`].
    pub(crate) fn adapt(pages_text: &[&str]) -> Result<Snapshot> {
        let reader = Reader {
            dialect: TypeScriptDialect,
        };
        let mut pages = vec![];
        for text in pages_text {
            let objects = reader.objects(&Page::parse(text))?;
            if !objects.is_empty() {
                pages.push(objects);
            }
        }
        if pages.is_empty() {
            bail!(
                "no TypeDoc declaration page found; give the directory written by `typedoc --html`"
            );
        }
        let package = pages
            .iter()
            .find_map(|p| p[0].sig.package.as_deref())
            .filter(|t| *t != "Documentation")
            .unwrap_or_default()
            .to_string();
        let mut cx = HtmlCtx {
            known: pages.iter().map(|p| p[0].path.clone()).collect(),
            used: HashSet::new(),
            out: vec![],
            unresolved: vec![],
        };
        for page in &pages {
            for object in page {
                cx.build(object, &Scope::default());
            }
        }
        cx.out.sort_by(|a, b| a.id.cmp(&b.id));
        cx.unresolved
            .sort_by(|a, b| (&a.symbol, &a.reason).cmp(&(&b.symbol, &b.reason)));
        Ok(Snapshot {
            schema_version: SCHEMA_VERSION,
            language: "typescript".into(),
            package,
            source: SourceInfo {
                tool: "typedoc".into(),
                tool_version: None,
                format_version: None,
            },
            symbols: cx.out,
            unresolved: cx.unresolved,
        })
    }
}
