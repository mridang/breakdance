//! The Java dialect: one entry per class page, its members nested inside it.

use super::class::class_page;
use crate::base::html::{Dialect, Entry, Page};
use crate::java::dump::{JMember, JType};
use anyhow::Result;
use std::collections::BTreeMap;

/// The Java signature of an entry: a type or one of its members.
pub(crate) enum Decl {
    Type(JType),
    Member(JMember),
}

impl Default for Decl {
    fn default() -> Self {
        Decl::Type(JType::default())
    }
}

/// The javadoc dialect, with the constant values read from `constant-values.html`.
pub(crate) struct Java {
    pub(crate) consts: BTreeMap<String, (String, String)>,
}

impl Dialect for Java {
    type Sig = Decl;

    fn objects(&self, page: &Page) -> Result<Vec<Entry<Decl>>> {
        let Some(mut t) = class_page(page.root(), &self.consts) else {
            return Ok(vec![]);
        };
        let members = std::mem::take(&mut t.members);
        let mut entry = Entry::new(
            static_kind(&t.kind),
            t.qualified_name.clone(),
            t.modifiers.clone(),
            Decl::Type(t),
        );
        entry.members = members.into_iter().map(member_entry).collect();
        Ok(vec![entry])
    }
}

fn member_entry(m: JMember) -> Entry<Decl> {
    Entry::new(
        static_kind(&m.kind),
        m.name.clone(),
        m.modifiers.clone(),
        Decl::Member(m),
    )
}

/// The kind names javadoc pages produce, as static strings.
fn static_kind(kind: &str) -> &'static str {
    const KINDS: [&str; 9] = [
        "CLASS",
        "INTERFACE",
        "ENUM",
        "RECORD",
        "ANNOTATION_TYPE",
        "FIELD",
        "METHOD",
        "CONSTRUCTOR",
        "ENUM_CONSTANT",
    ];
    KINDS
        .into_iter()
        .find(|k| *k == kind)
        .unwrap_or("RECORD_COMPONENT")
}

#[cfg(test)]
#[path = "dialect.test.rs"]
mod tests;
