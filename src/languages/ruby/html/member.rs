//! One method or attribute of a YARD page, read from its heading and detail block, and the entries
//! it becomes.

use super::attribute::Attribute;
use super::param_list::ParamList;
use crate::base::html::Entry;
use crate::languages::ruby::dump::{Access, RbSig, Scope, Tag};

/// A member: its heading, visibility, docstring, tags and source location.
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

    /// The entries the member becomes: an attribute with its reader and writer, or one method.
    pub(crate) fn entries(&self, owner: &str) -> Vec<Entry<RbSig>> {
        if self.attr {
            Attribute::new(self).entries(owner)
        } else {
            vec![self.method(owner)]
        }
    }

    /// The method entry under `owner`, with the parameters and aliases its heading lists.
    fn method(&self, owner: &str) -> Entry<RbSig> {
        let mut e = self.entry(owner, self.member.clone(), false);
        e.sig.params = ParamList::new(&self.rest).params();
        e.sig.aliases = self.aliases.clone();
        e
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
