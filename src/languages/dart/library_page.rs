//! Reads a library page of a `dart doc` package: its functions, properties, constants and typedefs.

use super::docs::DocLines;
use super::link::{Read, Seen, TypeText};
use super::member::MemberKind;
use super::model::{Entry, Flags, Kind, Sig};
use super::row::{Row, Summary};
use super::site::Ctx;
use crate::base::html::Node;
use std::iter::once;

/// The library a page documents: its name, the directory of its page, and its entry file.
pub(crate) struct LibraryPage<'a> {
    /// The main content of the page.
    main: Node<'a>,
    /// The name of the library.
    name: String,
    /// The directory of the page.
    dir: String,
    /// The entry file the breadcrumb names, when the library names one.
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
    pub(crate) fn entries(&self, prefix: &str, cx: &Ctx) -> Vec<Read> {
        Summary::all(self.main)
            .into_iter()
            .filter_map(|section| section.id().map(|sec| (sec, section.rows())))
            .flat_map(|(sec, rows)| {
                rows.into_iter()
                    .flat_map(move |row| library_row(sec, &row, prefix, cx))
                    .collect::<Vec<Read>>()
            })
            .collect()
    }
}

/// The entries one row of a library page declares: a member, with its setter first when the row
/// is a getter and setter, or a typedef.
fn library_row(sec: &str, row: &Row<'_>, prefix: &str, cx: &Ctx) -> Vec<Read> {
    match sec {
        "functions" | "properties" | "constants" => {
            let class = match sec {
                "functions" => "instance-methods",
                "properties" => "instance-properties",
                other => other,
            };
            match row.member(class, &cx.lib, cx) {
                None => vec![],
                Some((m, e, seen)) => {
                    let e = e.map_sig(|s| Sig {
                        flags: Flags {
                            is_static: false,
                            ..s.flags
                        },
                        declared_in: Some(prefix.to_string()),
                        kind: m.library_kind(),
                        ..s
                    });
                    let setter = (m == MemberKind::Pair)
                        .then(|| (MemberKind::pair_setter(&e), Seen::default()));
                    setter.into_iter().chain(once((e, seen))).collect()
                }
            }
        }
        "typedefs" => typedef(row, cx).into_iter().collect(),
        _ => vec![],
    }
}

/// The typedef a summary row declares: its name, the type it aliases and its docs.
fn typedef(row: &Row<'_>, cx: &Ctx) -> Option<Read> {
    let name = row.name().map(|e| e.text())?;
    let (aliased, seen) = match row.dt.first(Row::SIGNATURE) {
        Some(s) => TypeText::new(s).read(cx),
        None => (String::new(), Seen::default()),
    };
    let entry = Entry {
        docs: row.summary().map(|d| DocLines::new(&d).render()),
        sig: Sig {
            aliased: Some(aliased.trim_start_matches('=').trim().to_string()),
            ..Sig::of(Kind::Typedef)
        },
        ..Kind::Typedef.entry(&name)
    };
    Some((entry, seen))
}
