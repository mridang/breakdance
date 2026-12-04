//! Reads one method entry of a YARD page: its heading, visibility, docstring, tags and source
//! location.

use crate::base::html::Entry;
use crate::ruby::dump::{Access, RbSig, Scope, Tag};

/// One method or attribute entry of a page, read from its heading and detail block.
pub(crate) struct Member {
    pub(crate) attr: bool,
    pub(crate) member: String,
    pub(crate) scope: Scope,
    pub(crate) sep: &'static str,
    pub(crate) rest: String,
    pub(crate) extras: String,
    pub(crate) vis: Option<Access>,
    pub(crate) deprecated: bool,
    pub(crate) doc: Option<String>,
    pub(crate) tags: Vec<Tag>,
    pub(crate) file: Option<String>,
    pub(crate) line: Option<u64>,
    pub(crate) aliases: Vec<String>,
}

impl Member {
    /// True when the heading's extras carry the word, such as `readonly` or `private`.
    pub(crate) fn has(&self, word: &str) -> bool {
        self.extras
            .split(|c: char| !c.is_alphanumeric())
            .any(|x| x == word)
    }

    /// The method entry named `name` under the type `owner`, with the fields every member shares.
    pub(crate) fn entry(&self, owner: &str, name: String, accessor: bool) -> Entry<RbSig> {
        let path = format!("{owner}{}{name}", self.sep);
        let sig = RbSig {
            visibility: self.vis,
            deprecated: self.deprecated,
            tags: self.tags.clone(),
            file: self.file.clone(),
            line: self.line,
            scope: self.scope,
            accessor,
            explicit: true,
            ..Default::default()
        };
        let mut e = Entry::new("method", path, vec![], sig);
        e.name = name;
        e.docs = self.doc.clone();
        e
    }
}

/// The reader and writer an attribute member expands to: its name, and whether it has each.
pub(crate) fn attribute_of(m: &Member) -> (String, bool, bool) {
    let writer_entry = m.member.ends_with('=');
    let base = m.member.trim_end_matches('=').to_string();
    let read = !writer_entry && !m.has("writeonly");
    let write = writer_entry || !m.has("readonly");
    (base, read, write)
}
