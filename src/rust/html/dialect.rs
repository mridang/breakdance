//! The rustdoc dialect: reads one rendered page into an entry whose members are the page's fields,
//! variants, methods and impl members.

use super::*;
use crate::base::html::{Dialect, Entry, Page as Doc};
use anyhow::Result;

/// The rustdoc HTML dialect.
pub(crate) struct RustDialect;

impl Dialect for RustDialect {
    type Sig = RustSig;

    fn objects(&self, page: &Doc) -> Result<Vec<Entry<RustSig>>> {
        let Some(head) = Page::parse(page) else {
            return Ok(vec![]);
        };
        let krate = head.module.split("::").next().unwrap_or("").to_string();
        let mut acc = Acc::default();
        if head.kind == "mod" {
            module(&head, &mut acc, &krate);
        } else if ITEM_KINDS.contains(&head.kind.as_str()) {
            item(&head, &mut acc, &krate);
        }
        Ok(vec![entry_of(&head, acc)])
    }
}
