//! Reads one method entry of a YARD page: its heading, visibility, docstring, tags and source
//! location.

use crate::ruby::dump::Tag;
use crate::ruby::dump::YAttr;

/// One method or attribute entry of a page, read from its heading and detail block.
pub(crate) struct Member {
    pub(crate) attr: bool,
    pub(crate) member: String,
    pub(crate) scope: &'static str,
    pub(crate) sep: &'static str,
    pub(crate) rest: String,
    pub(crate) extras: String,
    pub(crate) vis: Option<String>,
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
}

/// The reader and writer entries an attribute member expands to, with the attribute's record.
pub(crate) fn attribute_of(m: &Member) -> (YAttr, bool, bool) {
    let writer_entry = m.member.ends_with('=');
    let base = m.member.trim_end_matches('=').to_string();
    let read = !writer_entry && !m.has("writeonly");
    let write = writer_entry || !m.has("readonly");
    let attr = YAttr {
        scope: Some(m.scope.into()),
        name: base,
        read,
        write,
    };
    (attr, read, write)
}
