//! The members of a YARD page: the summary entries that list them, the constants, and the methods
//! and attributes read from their detail blocks, with the entries each one becomes.

use super::docstring::{Docstring, tag_list};
use super::model::{Access, RbSig, Scope, Tag};
use super::signature::heading_params;
use crate::base::html::{Entry, Node};
use std::collections::BTreeMap;
use std::iter::once;

/// The summary entries of the page's content.
const SUMMARY_ITEMS: &str = "ul.summary > li";
/// The link that names a summary entry's member by its anchor.
const SUMMARY_LINK: &str = "a";
/// The definition lists of constants.
const CONSTANT_LISTS: &str = "dl.constants";
/// The documentation of a member, as a child of its detail block.
const DOCSTRING: &str = ".docstring";
/// The documentation a constant's `dt` carries, as a descendant of the term.
const TERM_DOCSTRING: &str = ".docstring";
/// The value of a constant, as a preformatted block.
const PRE: &str = "pre";
/// The detail blocks of methods and attributes.
const METHOD_DETAILS: &str = ".method_details";
/// The heading of a member, which carries its name and parameters.
const SIGNATURE: &str = ".signature";
/// The tag section of a member's documentation.
const TAGS: &str = ".tags";
/// The table that names the file and line a member is defined on.
const SOURCE_CODE: &str = ".source_code";
/// The file line inside the source table.
const SOURCE_FILE: &str = ".info.file";
/// The name of a member inside its heading.
const HEADING_NAME: &str = "strong";
/// The extra words of a member's heading, such as `readonly`.
const HEADING_EXTRAS: &str = "span.extras";
/// The aliases listed under a heading, each with its anchor.
const ALIASES: &str = ".aliases span[id]";
/// The parts of a heading that are not its parameter list and so are left out of its rest.
const REST_SKIPPED: &[&str] = &[".aliases", ".extras", ".note", ".deprecated"];

/// What a page's summary says about one member: its visibility and whether it is deprecated. A
/// member the summary does not list has no visibility and is not deprecated.
#[derive(Clone, Copy, Default)]
pub(crate) struct Listed {
    /// The visibility the summary entry gives, when it gives one.
    pub(crate) visibility: Option<Access>,
    /// Whether the summary entry marks the member deprecated.
    pub(crate) deprecated: bool,
}

/// The summary entries of a page, by heading anchor. A later entry for an anchor replaces an
/// earlier one.
pub(crate) struct Summary(BTreeMap<String, Listed>);

impl Summary {
    /// Reads the summary entries of the page's content.
    pub(crate) fn new(content: Node<'_>) -> Self {
        Self(
            content
                .all(SUMMARY_ITEMS)
                .into_iter()
                .filter_map(|li| {
                    let href = li.first(SUMMARY_LINK).and_then(|a| a.attr("href"))?;
                    let visibility = ["public", "protected", "private"]
                        .into_iter()
                        .find(|v| li.has_class(v))
                        .and_then(Access::parse);
                    let listed = Listed {
                        visibility,
                        deprecated: li.has_class("deprecated"),
                    };
                    Some((href.trim_start_matches('#').to_string(), listed))
                })
                .collect(),
        )
    }

    /// What the summary lists under the anchor: nothing when the anchor has no entry.
    pub(crate) fn listed(&self, anchor: &str) -> Listed {
        self.0.get(anchor).copied().unwrap_or_default()
    }
}

/// A constant, read from its `dt` and the `dd` after it.
#[derive(Default)]
pub(crate) struct Constant {
    /// The constant's name.
    pub(crate) name: String,
    /// The docstring the constant's `dt` carries.
    pub(crate) docs: Option<String>,
    /// The value the `dd` shows, as written.
    pub(crate) value: Option<String>,
}

impl Constant {
    /// The constant a `dt` names, from its id `<name>-constant`; none for any other term.
    fn from_term(term: Node<'_>) -> Option<Self> {
        let name = term.attr("id")?.strip_suffix("-constant")?.to_string();
        Some(Self {
            name,
            docs: term
                .first(TERM_DOCSTRING)
                .and_then(|d| Docstring::new(d).text()),
            value: None,
        })
    }

    /// The entry of this constant under the type `owner`. YARD marks no constant visibility, so
    /// constants are public.
    pub(crate) fn entry(&self, owner: &str) -> Entry<RbSig> {
        let sig = RbSig {
            visibility: Some(Access::Public),
            value: self.value.clone(),
            ..Default::default()
        };
        Entry {
            name: self.name.clone(),
            docs: self.docs.clone(),
            ..Entry::new("constant", format!("{owner}::{}", self.name), vec![], sig)
        }
    }
}

/// The constants of a page, in document order, from every `dl.constants` list.
pub(crate) fn constants(content: Node<'_>) -> Vec<Constant> {
    content
        .all(CONSTANT_LISTS)
        .into_iter()
        .flat_map(constant_list)
        .collect()
}

/// The constants of one list: each constant is a `dt` naming it, followed by a `dd` with its value.
/// A `dd` takes the constant the `dt` before it names; a `dt` that names no constant takes nothing.
fn constant_list(list: Node<'_>) -> Vec<Constant> {
    list.children()
        .into_iter()
        .fold(
            (None::<Constant>, Vec::<Constant>::new()),
            |(pending, out), item| match item.tag() {
                "dt" => (Constant::from_term(item), out),
                "dd" => match pending {
                    Some(constant) => {
                        let value = item.first(PRE).map(|pre| pre.text());
                        let out = out
                            .into_iter()
                            .chain(once(Constant { value, ..constant }))
                            .collect();
                        (None, out)
                    }
                    None => (None, out),
                },
                _ => (pending, out),
            },
        )
        .1
}

/// The methods and attributes of a page, in document order. A detail block with no heading name
/// documents no member and is skipped.
pub(crate) fn members(content: Node<'_>, summary: &Summary) -> Vec<Member> {
    content
        .all(METHOD_DETAILS)
        .into_iter()
        .filter_map(|block| member(block, summary))
        .collect()
}

/// A method or attribute: its heading, visibility, docstring, tags and source location.
pub(crate) struct Member {
    /// True for an attribute, which becomes a property with its reader and writer.
    pub(crate) attr: bool,
    /// The name the heading gives.
    pub(crate) member: String,
    /// Whether the member is a class member or an instance member.
    pub(crate) scope: Scope,
    /// The separator between the owner and the name: `.` for a class member, `#` otherwise.
    pub(crate) sep: &'static str,
    /// What follows the name in the heading, such as the parameter list.
    pub(crate) rest: String,
    /// The extra words the heading carries, such as `readonly` or `private`.
    pub(crate) extras: String,
    /// The visibility, from the summary or the heading's words.
    pub(crate) vis: Option<Access>,
    /// Whether the member is deprecated.
    pub(crate) deprecated: bool,
    /// The docstring as plain text.
    pub(crate) doc: Option<String>,
    /// The tags of the member's documentation, with the notes its docstring carries.
    pub(crate) tags: Vec<Tag>,
    /// The file the member is defined in.
    pub(crate) file: Option<String>,
    /// The line the member is defined on.
    pub(crate) line: Option<u64>,
    /// The names the heading lists as aliases.
    pub(crate) aliases: Vec<String>,
}

impl Member {
    /// True when the heading's extras carry the word, such as `readonly` or `private`.
    fn has(&self, word: &str) -> bool {
        has_word(&self.extras, word)
    }

    /// The entries the member becomes: an attribute with its reader and writer, or one method.
    pub(crate) fn entries(&self, owner: &str) -> Vec<Entry<RbSig>> {
        if self.attr {
            attribute_entries(self, owner)
        } else {
            vec![self.method(owner)]
        }
    }

    /// The method entry under `owner`, with the parameters and aliases its heading lists.
    fn method(&self, owner: &str) -> Entry<RbSig> {
        let sig = RbSig {
            params: heading_params(&self.rest),
            aliases: self.aliases.clone(),
            ..self.sig(false)
        };
        self.named_entry(owner, self.member.clone(), sig)
    }

    /// The method entry named `name` under the type `owner`, with the fields every member shares.
    fn entry(&self, owner: &str, name: String, accessor: bool) -> Entry<RbSig> {
        self.named_entry(owner, name, self.sig(accessor))
    }

    /// The fields every member shares, with the parameters and aliases left empty.
    fn sig(&self, accessor: bool) -> RbSig {
        RbSig {
            visibility: self.vis,
            deprecated: self.deprecated,
            tags: self.tags.clone(),
            file: self.file.clone(),
            line: self.line,
            scope: self.scope,
            accessor,
            explicit: true,
            ..Default::default()
        }
    }

    /// A method entry named `name` under `owner`, carrying `sig`.
    fn named_entry(&self, owner: &str, name: String, sig: RbSig) -> Entry<RbSig> {
        let path = format!("{owner}{}{name}", self.sep);
        Entry {
            name,
            docs: self.doc.clone(),
            ..Entry::new("method", path, vec![], sig)
        }
    }
}

/// The entries of an attribute: the property under `owner`, then its reader and its writer as
/// method entries, for each one it has.
fn attribute_entries(member: &Member, owner: &str) -> Vec<Entry<RbSig>> {
    let writer_entry = member.member.ends_with('=');
    let base = member.member.trim_end_matches('=').to_string();
    let read = !writer_entry && !member.has("writeonly");
    let write = writer_entry || !member.has("readonly");
    let sig = RbSig {
        scope: member.scope,
        read,
        write,
        ..Default::default()
    };
    let path = format!("{owner}{}{base}", member.sep);
    let property = Entry {
        name: base.clone(),
        ..Entry::new("attribute", path, vec![], sig)
    };
    let accessors = [(read, base.clone()), (write, format!("{base}="))];
    once(property)
        .chain(
            accessors
                .into_iter()
                .filter(|(on, _)| *on)
                .map(|(_, name)| member.entry(owner, name, true)),
        )
        .collect()
}

/// The member a detail block documents, read against the page's summary. A block whose heading is
/// missing, or names nothing, documents no member.
fn member(block: Node<'_>, summary: &Summary) -> Option<Member> {
    let heading = Heading::new(block.child(SIGNATURE)?);
    let name = heading.member_name()?;
    let listed = summary.listed(&heading.anchor());
    let class_method = heading.is_class_method();
    let extras = heading.extras();
    let fallback = ["private", "protected"]
        .into_iter()
        .find(|w| has_word(&extras, w))
        .and_then(Access::parse);
    let docstring = block.child(DOCSTRING).map(Docstring::new);
    let tags: Vec<Tag> = block
        .child(TAGS)
        .map(tag_list)
        .unwrap_or_default()
        .into_iter()
        .chain(docstring.into_iter().flat_map(|d| d.notes()))
        .collect();
    let source = block
        .child(SOURCE_CODE)
        .map(source_location)
        .unwrap_or_default();
    let deprecated =
        listed.deprecated || tags.iter().any(|t| t.tag.as_deref() == Some("deprecated"));
    Some(Member {
        attr: block
            .parent()
            .and_then(|p| p.attr("id"))
            .is_some_and(|i| i.ends_with("attr_details")),
        rest: heading.rest(&name),
        member: name,
        scope: if class_method {
            Scope::Class
        } else {
            Scope::Instance
        },
        sep: if class_method { "." } else { "#" },
        extras,
        vis: listed.visibility.or(fallback),
        deprecated,
        doc: docstring.and_then(|d| d.text()),
        tags,
        file: source.file,
        line: source.line,
        aliases: heading.aliases(),
    })
}

/// The `h3` heading of one member, `<h3 id="name-instance_method" class="signature">`.
#[derive(Clone, Copy)]
struct Heading<'a>(Node<'a>);

impl<'a> Heading<'a> {
    /// Wraps a heading element.
    fn new(heading: Node<'a>) -> Self {
        Self(heading)
    }

    /// The heading's anchor, the id YARD gives it; empty when it has none.
    fn anchor(self) -> String {
        self.0.attr("id").unwrap_or("").to_string()
    }

    /// True when the anchor names a class method rather than an instance method.
    fn is_class_method(self) -> bool {
        self.anchor().ends_with("-class_method")
    }

    /// The member's name: the text of the heading's `strong`, when there is one.
    fn member_name(self) -> Option<String> {
        self.0.first(HEADING_NAME).map(|e| e.text())
    }

    /// What follows the member's name in the heading, such as `(a, b = 1)  ⇒ Type`.
    fn rest(self, member: &str) -> String {
        self.0
            .text_without(REST_SKIPPED)
            .trim_start_matches(['#', '.'])
            .strip_prefix(member)
            .unwrap_or("")
            .to_string()
    }

    /// The words in the heading's extras, such as `readonly` or `private`.
    fn extras(self) -> String {
        self.0
            .first(HEADING_EXTRAS)
            .map(|e| e.text())
            .unwrap_or_default()
    }

    /// The names of the aliases listed under the heading.
    fn aliases(self) -> Vec<String> {
        self.0.all(ALIASES).iter().map(|e| e.text()).collect()
    }
}

/// The file and line of a definition, as YARD's `File 'x.rb', line 12` gives them. Either is none
/// when the page does not name it.
#[derive(Default)]
struct SourceLocation {
    /// The file the definition is in.
    file: Option<String>,
    /// The line the definition starts on.
    line: Option<u64>,
}

/// The file and line from a member's source table, such as `File 'lib/x.rb', line 12`.
fn source_location(table: Node<'_>) -> SourceLocation {
    let info = table
        .first(SOURCE_FILE)
        .map(Node::raw_text)
        .unwrap_or_default();
    let file = info
        .split_once("File '")
        .and_then(|(_, r)| r.split_once('\''))
        .map(|(f, _)| f.to_string());
    let line = info
        .rsplit_once("line ")
        .and_then(|(_, n)| n.trim().parse::<u64>().ok());
    SourceLocation { file, line }
}

/// True when the text holds the word as one of its alphanumeric runs.
fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric())
        .any(|x| x == word)
}
