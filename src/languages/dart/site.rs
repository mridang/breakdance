//! Reads the `dart doc` pages of one package into the typed package the converter reads, with the
//! notes for what the pages leave out. Every page is read against what the whole set of pages says
//! about the libraries, the exports and the member sources; a page writes nothing back.

use super::builtins::BUILTINS;
use super::link::Seen;
use super::model::{Entry, MemberSources, Package, Sig, Stub, prefix_of};
use super::node::{Node, Page};
use super::page_kind::{Doc, PageKind};
use crate::model::Unresolved;
use anyhow::{Result, anyhow, bail};
use std::collections::{BTreeMap, BTreeSet};

/// The names the pages use without a link that need no note: keywords and builtins.
const SKIP: &[&str] = &[
    "Function",
    "required",
    "covariant",
    "late",
    "final",
    "const",
    "extends",
    "super",
    "this",
    "new",
    "static",
    "get",
    "set",
    "operator",
    "external",
    "factory",
    "abstract",
];

/// What every page read knows about the package before it reads a page.
pub(crate) struct Ctx {
    /// The name of the entry library: the owner of its top-level members.
    pub(crate) lib: String,
    /// The directory of the entry library's page.
    pub(crate) dir: String,
    /// The id prefix of the entry library's declarations.
    pub(crate) prefix: String,
    /// Whether the pages hold one library, so every declaration belongs to the entry library.
    pub(crate) single: bool,
    /// Library directory to the id prefix of its declarations.
    pub(crate) libs: BTreeMap<String, String>,
    /// The declarations the entry library lists, as (directory, name).
    pub(crate) exported: BTreeSet<(String, String)>,
    /// The source each member page declares, by (owner, name).
    pub(crate) member_decl: BTreeMap<(String, String), String>,
}

/// What one page read yields: its entries, the type text it read, the notes it leaves, and for a
/// declaration page the names of its type parameters.
struct PageRead {
    /// The entries the page declares.
    entries: Vec<Entry>,
    /// What the type text on the page says.
    seen: Seen,
    /// The notes the page leaves.
    notes: Vec<Unresolved>,
    /// The type parameter names of a declaration page that was read.
    tparams: Option<Vec<String>>,
}

impl PageRead {
    /// A page that yields nothing and leaves no note.
    fn none() -> Self {
        Self {
            entries: vec![],
            seen: Seen::default(),
            notes: vec![],
            tparams: None,
        }
    }
}

/// Reads the pages of one package into the package and the notes for what the pages could not read.
/// The inputs are the library page and one page per declaration and member.
pub(crate) fn read(pages: &[&str]) -> Result<(Package, Vec<Unresolved>)> {
    if pages.is_empty() {
        bail!("no dart HTML pages given");
    }
    let parsed: Vec<Page> = pages.iter().map(|p| Page::parse(p)).collect();
    let docs: Vec<Doc> = parsed
        .iter()
        .map(|p| Doc::new(Node::wrap(p.root())))
        .collect();
    let package = docs
        .iter()
        .find_map(Doc::package_name)
        .filter(|p| !p.is_empty())
        .ok_or_else(|| anyhow!("dart HTML pages name no package (dartdoc layout)"))?;
    let kinds: Vec<Option<PageKind>> = docs.iter().map(PageKind::of).collect();
    let libraries = Library::collect(&kinds, &package);
    let Some(entry) = libraries.first() else {
        bail!("no dartdoc library page (<library>/index.html) among the inputs");
    };
    let lib_name = entry.name.clone();
    let dir = entry.dir.clone();
    let entry_file = entry
        .entry
        .clone()
        .unwrap_or_else(|| format!("{lib_name}.dart"));
    let prefix = prefix_of(&package, &entry_file);
    let exported = exported_decls(&docs, &kinds, &dir);
    let (libs, lib_notes) = register_libraries(&libraries, &lib_name, &prefix, &package, &exported);
    let cx = Ctx {
        lib: lib_name.clone(),
        dir,
        prefix: prefix.clone(),
        single: libraries.len() == 1,
        libs,
        exported,
        member_decl: member_decls(&kinds),
    };
    let reads: Vec<PageRead> = kinds
        .iter()
        .map(|kind| read_page(kind.as_ref(), &cx))
        .collect();

    let entries: Vec<Entry> = reads
        .iter()
        .flat_map(|r| r.entries.iter().cloned())
        .collect();
    let seen = Seen::all(reads.iter().map(|r| r.seen.clone()));
    let page_notes = reads.iter().flat_map(|r| r.notes.iter().cloned());
    let tparams: BTreeSet<String> = reads
        .iter()
        .rev()
        .find_map(|r| r.tparams.clone())
        .unwrap_or_default()
        .into_iter()
        .chain(docs.iter().flat_map(|d| d.type_parameter_names()))
        .collect();

    let sources: MemberSources = entries
        .iter()
        .filter_map(|e| {
            e.sig.source.as_ref().map(|s| {
                (
                    (s.owner.clone(), e.name.clone()),
                    (s.annotations.clone(), s.factory),
                )
            })
        })
        .rev()
        .collect();
    let filed: Vec<Entry> = entries
        .into_iter()
        .filter(|e| e.sig.source.is_none())
        .collect();
    let pkg = Package::filed(&package, &entry_file, &filed).attached(&sources, &lib_name);

    let refs = seen.referenced();
    let (hidden, unlinked_notes) = unlinked(&pkg, &seen.unlinked, &refs, &tparams, &prefix);
    let pkg = Package { hidden, ..pkg };
    let referenced = referenced(&pkg, refs, &prefix);
    let pkg = Package { referenced, ..pkg };
    let notes = lib_notes
        .into_iter()
        .chain(page_notes)
        .chain(unlinked_notes)
        .collect();
    Ok((pkg, notes))
}

/// Reads one page against the package's context: a library page of the entry library, a
/// declaration of the entry library or one it exports, or a member page. A declaration of another
/// library is noted as skipped; a sidebar, search or 404 page has nothing.
fn read_page(kind: Option<&PageKind<'_>>, cx: &Ctx) -> PageRead {
    match kind {
        Some(PageKind::Library(lib)) if lib.dir() == cx.dir => {
            let (entries, seen): (Vec<Entry>, Vec<Seen>) =
                lib.entries(&cx.prefix, cx).into_iter().unzip();
            PageRead {
                entries,
                seen: Seen::all(seen),
                ..PageRead::none()
            }
        }
        Some(PageKind::Declaration(decl))
            if decl.library() == cx.lib
                || cx.single
                || cx
                    .exported
                    .contains(&(decl.dir().to_string(), decl.name().to_string())) =>
        {
            let (entry, seen) = decl.entry(cx);
            let tparams = entry
                .sig
                .type_params
                .iter()
                .map(|t| t.name.clone())
                .collect();
            let entry = entry.map_sig(|s| Sig {
                declared_in: Some(cx.prefix.clone()),
                ..s
            });
            PageRead {
                entries: vec![entry],
                seen,
                tparams: Some(tparams),
                ..PageRead::none()
            }
        }
        Some(PageKind::Member(member)) => PageRead {
            entries: vec![member.entry()],
            ..PageRead::none()
        },
        Some(PageKind::Declaration(decl)) => PageRead {
            notes: vec![Unresolved {
                symbol: None,
                reason: format!(
                    "{} skipped: it belongs to library {}",
                    decl.name(),
                    decl.library()
                ),
            }],
            ..PageRead::none()
        },
        Some(PageKind::Library(_) | PageKind::Typedef) | None => PageRead::none(),
    }
}

/// One library page: its name, the directory of its page and its entry file, when it names one.
struct Library {
    /// The name of the library.
    name: String,
    /// The directory of its page.
    dir: String,
    /// The entry file the page names, when it names one.
    entry: Option<String>,
}

impl Library {
    /// The library pages among the pages, the one named like the package first.
    fn collect(kinds: &[Option<PageKind<'_>>], package: &str) -> Vec<Library> {
        kinds
            .iter()
            .filter_map(|k| match k {
                Some(PageKind::Library(lib)) => Some(Library {
                    name: lib.name().to_string(),
                    dir: lib.dir().to_string(),
                    entry: lib.entry(),
                }),
                _ => None,
            })
            .enumerate()
            .map(|(i, lib)| ((lib.name != package, i), lib))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect()
    }
}

/// Maps each library directory to the id prefix of its declarations. The entry library keeps its
/// prefix, and so does a library whose declarations the entry re-exports; any other library is
/// noted as skipped, since a snapshot holds one library.
fn register_libraries(
    libraries: &[Library],
    lib_name: &str,
    prefix: &str,
    package: &str,
    exported: &BTreeSet<(String, String)>,
) -> (BTreeMap<String, String>, Vec<Unresolved>) {
    let mapped: Vec<((String, String), Option<Unresolved>)> = libraries
        .iter()
        .map(|lib| {
            let is_exported = exported.iter().any(|(dir, _)| dir == &lib.dir);
            if lib.name == lib_name || is_exported {
                ((lib.dir.clone(), prefix.to_string()), None)
            } else {
                let note = Unresolved {
                    symbol: None,
                    reason: format!("library {} skipped: one library per snapshot", lib.name),
                };
                (
                    (
                        lib.dir.clone(),
                        format!("package:{package}/{}.dart", lib.name),
                    ),
                    Some(note),
                )
            }
        })
        .collect();
    let libs = mapped.iter().map(|(entry, _)| entry.clone()).collect();
    let notes = mapped.into_iter().filter_map(|(_, note)| note).collect();
    (libs, notes)
}

/// The declarations the entry library lists, as (directory, name). Its page links each one to the
/// page of the library that declares it (`../types_a/ClassA-class.html`), so the links give the
/// exports, and a declaration the entry does not list does not match.
fn exported_decls(
    docs: &[Doc<'_>],
    kinds: &[Option<PageKind<'_>>],
    entry_dir: &str,
) -> BTreeSet<(String, String)> {
    docs.iter()
        .zip(kinds)
        .filter(|(_, kind)| matches!(kind, Some(PageKind::Library(lib)) if lib.dir() == entry_dir))
        .flat_map(|(doc, _)| doc.hrefs())
        .filter_map(|href| decl_link(&href, entry_dir))
        .collect()
}

/// The (directory, name) a link to a declaration page names, or `None` for any other link.
fn decl_link(href: &str, entry_dir: &str) -> Option<(String, String)> {
    let path = href.split('#').next()?;
    if path.starts_with("http") {
        return None;
    }
    let path = path.trim_start_matches("../");
    let (dir, file) = match path.split_once('/') {
        Some((d, f)) => (d, f),
        None => (entry_dir, path),
    };
    let (name, kind) = file.strip_suffix(".html")?.rsplit_once('-')?;
    let declared = matches!(
        kind,
        "class" | "enum" | "mixin" | "extension" | "extension-type" | "typedef"
    );
    declared.then(|| (dir.to_string(), name.to_string()))
}

/// The source each member page declares, by its owner and name. The first page of a member wins.
fn member_decls(kinds: &[Option<PageKind<'_>>]) -> BTreeMap<(String, String), String> {
    kinds
        .iter()
        .flatten()
        .filter_map(|k| match k {
            PageKind::Member(member) => Some(member.source()),
            _ => None,
        })
        .map(|(owner, name, source)| ((owner, name), source))
        .rev()
        .collect()
}

/// The declarations of the package that a type name can name.
fn declarations(pkg: &Package) -> impl Iterator<Item = &Entry> {
    [
        &pkg.classes,
        &pkg.mixins,
        &pkg.enums,
        &pkg.extensions,
        &pkg.extension_types,
        &pkg.typedefs,
    ]
    .into_iter()
    .flatten()
}

/// The stubs and notes for the names the pages leave unlinked. A library-private name becomes a
/// stub, since it is not documented; any other name is noted as unlinked, so its origin stays
/// unknown. A name that is declared, linked, a builtin, a keyword or a type parameter needs
/// neither.
fn unlinked(
    pkg: &Package,
    found: &[String],
    refs: &BTreeMap<String, Vec<String>>,
    tparams: &BTreeSet<String>,
    prefix: &str,
) -> (Vec<Stub>, Vec<Unresolved>) {
    let declared: BTreeSet<&str> = declarations(pkg).map(|e| e.name.as_str()).collect();
    let wanted: Vec<&str> = found
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<&str>>()
        .into_iter()
        .filter(|n| {
            !(declared.contains(n)
                || refs.contains_key(*n)
                || BUILTINS.contains(n)
                || SKIP.contains(n)
                || tparams.contains(*n))
        })
        .collect();
    let (private, public): (Vec<&str>, Vec<&str>) =
        wanted.into_iter().partition(|n| n.starts_with('_'));
    let stubs = private
        .iter()
        .map(|n| Stub {
            name: n.to_string(),
            declared_in: prefix.to_string(),
        })
        .collect();
    let private_notes = private.iter().map(|n| Unresolved {
        symbol: Some(format!("{prefix}#{n}")),
        reason: concat!(
            "library-private type named by the public API; ",
            "not documented, so only a stub"
        )
        .into(),
    });
    let public_notes = public.iter().map(|n| Unresolved {
        symbol: None,
        reason: format!(
            "type `{n}` has no link in the docs: unexported in this package or a dependency; \
            origin unknown"
        ),
    });
    (stubs, private_notes.chain(public_notes).collect())
}

/// The libraries each referenced type name is declared in: the links the pages make, and the
/// classes and stubs the package declares, which belong to its entry library.
fn referenced(
    pkg: &Package,
    refs: BTreeMap<String, Vec<String>>,
    prefix: &str,
) -> BTreeMap<String, Vec<String>> {
    let names = pkg
        .classes
        .iter()
        .map(|e| e.name.clone())
        .chain(pkg.hidden.iter().map(|s| s.name.clone()));
    let own: Vec<(String, Vec<String>)> = names
        .filter(|n| !refs.contains_key(n))
        .map(|n| (n, vec![prefix.to_string()]))
        .collect();
    refs.into_iter().chain(own).collect()
}
