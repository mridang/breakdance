//! The Java dialect: one entry per class page, its members nested inside it.

use super::class_page::ClassPage;
use super::constants::Constants;
use super::decl::Decl;
use super::node::Node;
use crate::base::html::{Dialect, Entry, Page};
use crate::languages::java::dump::{JMember, Modifier};
use anyhow::Result;

/// The javadoc dialect, with the constant values read from `constant-values.html`.
pub(crate) struct Java {
    pub(crate) consts: Constants,
}

impl Dialect for Java {
    type Sig = Decl;

    fn objects(&self, page: &Page) -> Result<Vec<Entry<Decl>>> {
        let Some(mut t) = ClassPage::new(Node::new(page.root())).read(&self.consts) else {
            return Ok(vec![]);
        };
        let members = std::mem::take(&mut t.members);
        let mut entry = Entry::new(
            t.kind.name(),
            t.qualified_name.clone(),
            labels(&t.modifiers),
            Decl::Type(t),
        );
        entry.members = members.into_iter().map(member_entry).collect();
        Ok(vec![entry])
    }
}

fn member_entry(m: JMember) -> Entry<Decl> {
    Entry::new(
        m.kind.name(),
        m.name.clone(),
        labels(&m.modifiers),
        Decl::Member(m),
    )
}

/// The modifier words of an entry, as its labels.
fn labels(modifiers: &[Modifier]) -> Vec<String> {
    modifiers.iter().map(|m| m.word().to_string()).collect()
}

#[cfg(test)]
#[path = "dialect.test.rs"]
mod tests;
