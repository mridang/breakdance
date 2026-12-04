//! Reads a library page of a `dart doc` package: its functions, properties, constants and typedefs.

use super::context::Context;
use super::doc_lines::DocLines;
use super::member_kind::MemberKind;
use super::node::Node;
use super::row::Row;
use super::summary::Summary;
use super::type_text::TypeText;
use crate::base::html::Entry;
use crate::languages::dart::package::{Kind, Sig};

/// The library a page documents: its name, the directory of its page, and its entry file.
pub(crate) struct LibraryPage<'a> {
    main: Node<'a>,
    name: String,
    dir: String,
    entry: Option<String>,
}

impl<'a> LibraryPage<'a> {
    /// The library page whose main content is `main`.
    pub(crate) fn new(main: Node<'a>, name: String, dir: String, entry: Option<String>) -> Self {
        Self {
            main,
            name,
            dir,
            entry,
        }
    }

    /// The name of the library.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The directory of the library's page.
    pub(crate) fn dir(&self) -> &str {
        &self.dir
    }

    /// The entry file the breadcrumb names, when the library names one.
    pub(crate) fn entry(&self) -> Option<String> {
        self.entry.clone()
    }

    /// The entries of the library page, in row order: functions, getters, setters, variables and
    /// typedefs. Each member is declared in the entry file named by `prefix`.
    pub(crate) fn entries(&self, prefix: &str, cx: &mut Context) -> Vec<Entry<Sig>> {
        let mut out = vec![];
        for section in Summary::all(self.main) {
            let Some(sec) = section.id() else { continue };
            for row in section.rows() {
                match sec {
                    "functions" | "properties" | "constants" => {
                        let class = match sec {
                            "functions" => "instance-methods",
                            "properties" => "instance-properties",
                            other => other,
                        };
                        let owner = cx.lib.clone();
                        let Some((m, mut e)) = row.member(class, &owner, cx) else {
                            continue;
                        };
                        e.sig.flags.is_static = false;
                        e.sig.declared_in = Some(prefix.to_string());
                        e.sig.kind = m.library_kind();
                        if m == MemberKind::Pair {
                            out.push(MemberKind::pair_setter(&e));
                        }
                        out.push(e);
                    }
                    "typedefs" => out.extend(typedef(&row, cx)),
                    _ => {}
                }
            }
        }
        out
    }
}

/// The typedef a summary row declares: its name, the type it aliases and its docs.
fn typedef(row: &Row<'_>, cx: &mut Context) -> Option<Entry<Sig>> {
    let n = row.dt.first(".name").map(|e| e.read())?;
    let sig = row
        .dt
        .first(".signature")
        .map(|e| TypeText::new(e).read(cx))
        .unwrap_or_default();
    let mut e = Kind::Typedef.entry(&n);
    e.sig.aliased = Some(sig.trim_start_matches('=').trim().to_string());
    e.docs = row.summary().map(|d| DocLines::new(&d).render());
    Some(e)
}
