//! An attribute of a YARD page: an `attr_*` member, listed as a property with its reader and its
//! writer as methods.

use super::member::Member;
use crate::base::html::Entry;
use crate::languages::ruby::dump::RbSig;

/// An attribute member: its name without the writer's `=`, and whether it has a reader and a
/// writer.
pub(crate) struct Attribute<'m> {
    member: &'m Member,
    base: String,
    read: bool,
    write: bool,
}

impl<'m> Attribute<'m> {
    /// Reads the attribute from its member. A writer entry (`name=`) is a writer; otherwise the
    /// attribute has a reader unless it is `writeonly`, and a writer unless it is `readonly`.
    pub(crate) fn new(member: &'m Member) -> Self {
        let writer_entry = member.member.ends_with('=');
        Self {
            member,
            base: member.member.trim_end_matches('=').to_string(),
            read: !writer_entry && !member.has("writeonly"),
            write: writer_entry || !member.has("readonly"),
        }
    }

    /// The property entry under `owner`, then its reader and its writer as method entries.
    pub(crate) fn entries(&self, owner: &str) -> Vec<Entry<RbSig>> {
        let sig = RbSig {
            scope: self.member.scope,
            read: self.read,
            write: self.write,
            ..Default::default()
        };
        let path = format!("{owner}{}{}", self.member.sep, self.base);
        let mut property = Entry::new("attribute", path, vec![], sig);
        property.name = self.base.clone();
        let mut out = vec![property];
        let accessors = [
            (self.read, self.base.clone()),
            (self.write, format!("{}=", self.base)),
        ];
        for (on, name) in accessors {
            if on {
                out.push(self.member.entry(owner, name, true));
            }
        }
        out
    }
}
