//! Docblock parsing: the description and the tags of one raw docblock.

use crate::languages::php::convert::doc_tag::DocTag;

/// A parsed docblock: the description and its tags in order.
pub(crate) struct Doc {
    pub(crate) description: String,
    pub(crate) tags: Vec<DocTag>,
}

impl Doc {
    /// Parses a raw docblock into its description and tags, joining continuation lines into the
    /// tag they continue.
    pub(crate) fn parse(raw: &str) -> Doc {
        let mut lines: Vec<String> = vec![];
        for l in raw.lines() {
            let l = l.trim();
            let l = l.strip_prefix("/**").unwrap_or(l);
            let l = l.strip_suffix("*/").unwrap_or(l);
            let l = l.trim();
            let l = l.strip_prefix('*').unwrap_or(l);
            lines.push(l.strip_prefix(' ').unwrap_or(l).trim_end().to_string());
        }
        let mut desc: Vec<String> = vec![];
        let mut tags: Vec<DocTag> = vec![];
        for l in lines {
            let t = l.trim_start();
            if let Some(rest) = t.strip_prefix('@') {
                let (n, b) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                tags.push(DocTag {
                    name: n.to_string(),
                    body: b.trim().to_string(),
                });
            } else if let Some(last) = tags.last_mut() {
                if !t.is_empty() {
                    last.body.push(' ');
                    last.body.push_str(t);
                }
            } else {
                desc.push(l);
            }
        }
        let description = desc.join("\n").trim().to_string();
        Doc { description, tags }
    }

    /// The first tag with the given name, such as `deprecated`.
    pub(crate) fn tag(&self, name: &str) -> Option<&DocTag> {
        self.tags.iter().find(|t| t.name == name)
    }

    /// Whether the docblock has a tag with the given name.
    pub(crate) fn has_tag(&self, name: &str) -> bool {
        self.tag(name).is_some()
    }
}
