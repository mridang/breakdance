//! The pages of one package, and what they say together: the entry library, the libraries and
//! declarations it exports, the source each member's page declares and where its source link
//! points, and the types the read pages name, linked or not. A snapshot holds the entry library;
//! a declaration of another library it does not export is noted as skipped.

use super::item::{Item, Place};
use super::page::{DartPage, PageKind, Row, TypeText};
use super::types::Types;
use crate::model::{Location, Unresolved};
use anyhow::{Result, anyhow, bail};
use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;

/// The pages of one package, with the facts every page is read against.
pub(crate) struct Site {
    /// Every page, in input order.
    pages: Vec<DartPage>,
    /// The package's name.
    package: String,
    /// The entry library's name: the owner of its top-level members.
    lib: String,
    /// The directory of the entry library's page.
    dir: String,
    /// The entry library's file.
    file: String,
    /// The declarations the entry library links, as (directory, name).
    exported: BTreeSet<(String, String)>,
    /// The source each member's page shows, by (owner, name); the first page of a member wins.
    sources: BTreeMap<(String, String), String>,
    /// Where the source link of each member's or typedef's page points, by (owner, name); the
    /// first page wins.
    locations: BTreeMap<(String, String), Location>,
    /// Where the source link of the entry library's page points.
    located: Option<Location>,
}

impl Site {
    /// Names the compiler and the pages use without a link that need no note.
    const KEYWORDS: &'static str = "Function required covariant late final const extends super \
        this new static get set operator external factory abstract";

    /// Reads the pages of one package: the library page and a page per declaration and member.
    pub(crate) fn read(texts: &[&str]) -> Result<Self> {
        if texts.is_empty() {
            bail!("no dart HTML pages given");
        }
        let pages: Vec<DartPage> = texts.iter().map(|text| DartPage::read(text)).collect();
        let package = pages
            .iter()
            .find_map(DartPage::package)
            .filter(|p| !p.is_empty());
        let package = package
            .ok_or_else(|| anyhow!("dart HTML pages name no package (dartdoc layout)"))?
            .to_string();
        let libraries = Self::libraries_of(&pages, &package);
        let Some(entry) = libraries.first() else {
            bail!("no dartdoc library page (<library>/index.html) among the inputs");
        };
        let (lib, dir) = (entry.name().to_string(), entry.dir().to_string());
        let file = entry
            .entry_file()
            .map_or_else(|| format!("{lib}.dart"), String::from);
        let exported = libraries
            .iter()
            .filter(|page| page.dir() == dir)
            .flat_map(|page| page.hrefs())
            .filter_map(|href| Self::declaration_link(href, &dir))
            .collect();
        let located = entry.location();
        let members = pages.iter().filter(|page| page.kind() == PageKind::Member);
        let owned = pages
            .iter()
            .filter(|page| matches!(page.kind(), PageKind::Member | PageKind::Other));
        let locations = owned
            .rev()
            .filter_map(|page| {
                let key = (page.owner().to_string(), page.member_name().to_string());
                Some((key, page.location()?))
            })
            .collect();
        let sources = members
            .rev()
            .map(|page| {
                (
                    (page.owner().into(), page.member_name().into()),
                    page.source().into(),
                )
            })
            .collect();
        Ok(Self {
            package,
            lib,
            dir,
            file,
            exported,
            sources,
            locations,
            located,
            pages,
        })
    }

    /// The library pages, the one named like the package first.
    fn libraries_of<'a>(pages: &'a [DartPage], package: &str) -> Vec<&'a DartPage> {
        let libraries = pages.iter().filter(|page| page.kind() == PageKind::Library);
        let (named, others): (Vec<_>, Vec<_>) = libraries.partition(|page| page.name() == package);
        named.into_iter().chain(others).collect()
    }

    /// The (directory, name) a link to a declaration's page names; none for any other link.
    fn declaration_link(href: &str, dir: &str) -> Option<(String, String)> {
        let path = href.split('#').next()?;
        let path = path.trim_start_matches("../");
        let (dir, file) = path.split_once('/').unwrap_or((dir, path));
        let (name, kind) = file.strip_suffix(".html")?.rsplit_once('-')?;
        let declared = !href.starts_with("http") && DartPage::declares(kind);
        declared.then(|| (dir.to_string(), name.to_string()))
    }

    /// The package's name.
    pub(crate) fn package(&self) -> &str {
        &self.package
    }

    /// The entry library's file.
    pub(crate) fn file(&self) -> &str {
        &self.file
    }

    /// The id prefix of the entry library's declarations: `package:<name>/<entry file>`.
    pub(crate) fn prefix(&self) -> String {
        format!("package:{}/{}", self.package, self.file)
    }

    /// The source a member's page shows for the member `name` of `owner`.
    pub(crate) fn source(&self, owner: &str, name: &str) -> Option<&str> {
        let key = (owner.to_string(), name.to_string());
        self.sources.get(&key).map(String::as_str)
    }

    /// Where the source link of the page of the member `name` of `owner` points. An unnamed
    /// constructor's page is named like its class.
    pub(crate) fn location(&self, owner: &str, name: &str) -> Option<Location> {
        let named = (owner.to_string(), name.to_string());
        let unnamed = (name == "new").then(|| (owner.to_string(), owner.to_string()));
        let found = once(named)
            .chain(unnamed)
            .find_map(|key| self.locations.get(&key));
        found.cloned()
    }

    /// Where the source link of the page of the entry library's member `name` points.
    pub(crate) fn top_location(&self, name: &str) -> Option<Location> {
        self.location(&self.lib, name)
    }

    /// Where the entry library is, and whether that is derived rather than linked: its page's
    /// source link, else the file its breadcrumb names under `lib/`, with no line.
    pub(crate) fn library_location(&self) -> (Location, bool) {
        let derived = || Location {
            file: format!("lib/{}", self.file),
            line: None,
        };
        match &self.located {
            Some(location) => (location.clone(), false),
            None => (derived(), true),
        }
    }

    /// The id prefix of each library directory: the entry library's, for it and for a library
    /// it exports from, and otherwise the library's own, with a note that it is skipped.
    fn libraries(&self) -> (BTreeMap<String, String>, Vec<Unresolved>) {
        let libraries = Self::libraries_of(&self.pages, &self.package);
        let mapped = libraries.into_iter().map(|page| {
            let kept =
                page.name() == self.lib || self.exported.iter().any(|(d, _)| d == page.dir());
            let own = format!("package:{}/{}.dart", self.package, page.name());
            let note = format!("library {} skipped: one library per snapshot", page.name());
            let prefix = if kept { self.prefix() } else { own };
            (
                (page.dir().to_string(), prefix),
                (!kept).then(|| Self::note(None, note)),
            )
        });
        let (prefixes, notes): (Vec<_>, Vec<_>) = mapped.unzip();
        let prefixes = prefixes.into_iter().collect();
        (prefixes, notes.into_iter().flatten().collect())
    }

    /// A note the pages leave, on a symbol or on none.
    fn note(symbol: Option<String>, reason: String) -> Unresolved {
        Unresolved { symbol, reason }
    }

    /// The pages of the entry library's own directory.
    fn entry_pages(&self) -> impl Iterator<Item = &DartPage> {
        let pages = self.pages.iter();
        pages.filter(|page| page.kind() == PageKind::Library && page.dir() == self.dir)
    }

    /// The declarations the snapshot holds, in page order: those of the entry library, those it
    /// exports, or every one when the pages hold one library.
    pub(crate) fn declarations(&self) -> Vec<&DartPage> {
        let pages = self.pages.iter();
        pages
            .filter(|page| self.holds(page) == Some(true))
            .collect()
    }

    /// Whether the snapshot holds a declaration's page; none for a page of any other kind.
    fn holds(&self, page: &DartPage) -> Option<bool> {
        matches!(page.kind(), PageKind::Declaration(_)).then_some(())?;
        let single = Self::libraries_of(&self.pages, &self.package).len() == 1;
        let named = (page.dir().to_string(), page.name().to_string());
        Some(page.library() == self.lib || single || self.exported.contains(&named))
    }

    /// The members the entry library's rows declare, in row order.
    pub(crate) fn top_level(&self) -> Vec<Item<'_>> {
        let rows = self.entry_pages().flat_map(DartPage::rows);
        let rows =
            rows.filter(|row| matches!(row.section, "functions" | "properties" | "constants"));
        rows.flat_map(|row| Item::of(row, &self.lib, self, Place::Library))
            .collect()
    }

    /// The typedef rows of the entry library.
    pub(crate) fn typedefs(&self) -> Vec<Row<'_>> {
        let rows = self.entry_pages().flat_map(DartPage::rows);
        rows.filter(|row| row.section == "typedefs").collect()
    }

    /// The members a declaration's rows declare, in row order.
    pub(crate) fn members<'a>(&'a self, page: &'a DartPage) -> Vec<Item<'a>> {
        let place = match page.kind() == PageKind::Declaration("enum") {
            true => Place::Enum,
            false => Place::Type,
        };
        let item = |row| Item::of(row, page.name(), self, place);
        page.rows().into_iter().flat_map(item).collect()
    }

    /// Every type the read pages show: the members' types, the typedefs' aliased types and the
    /// declarations' supertypes.
    fn types(&self) -> Vec<TypeText<'_>> {
        let declarations = self.declarations();
        let members = declarations.iter().flat_map(|page| self.members(page));
        let typedefs = self.typedefs().into_iter();
        let typedefs = typedefs.flat_map(|row| row.first_signature());
        let labels = ["Inheritance", "Implemented types", "Mixed in types"];
        let labels = labels.into_iter().chain(["Superclass constraints"]);
        let supers = declarations.iter().flat_map(|page| {
            let lists = labels.clone().map(|label| page.supers(label).concat());
            lists.collect::<Vec<_>>().concat()
        });
        let items = self.top_level().into_iter().chain(members);
        let rows = items.flat_map(|item| item.types());
        rows.chain(typedefs).chain(supers).collect()
    }

    /// The library each type link names, as (name, library). Classes, mixins and extension types
    /// are `Name-kind.html`; enums, extensions and typedefs are a bare `Name.html`, which is a type
    /// only in a library's directory or `dart:`, never in a member's.
    fn link(href: &str, prefixes: &BTreeMap<String, String>) -> Option<(String, String)> {
        let path = href.split(['#', '?']).next()?;
        let segments: Vec<&str> = path.split('/').collect();
        let file = segments.last()?.strip_suffix(".html")?;
        let dir = *segments.get(segments.len().checked_sub(2)?)?;
        let external = path.starts_with("http://") || path.starts_with("https://");
        let core = dir.strip_prefix("dart-");
        let name = match file.split_once('-') {
            Some((name, kind)) => DartPage::declares(kind).then_some(name)?,
            None => {
                let listed = prefixes.contains_key(dir) || core.is_some();
                (listed && (!external || core.is_some())).then_some(file)?
            }
        };
        let lib = match (external, core) {
            (true, Some(core)) => format!("dart:{core}"),
            (true, None) => {
                let package = path.split("/documentation/").nth(1)?.split('/').next()?;
                format!("package:{package}/{dir}.dart")
            }
            (false, _) => {
                (prefixes.get(dir).cloned()).unwrap_or(format!("package:{dir}/{dir}.dart"))
            }
        };
        Some((name.to_string(), lib))
    }

    /// The libraries each linked type name is declared in, sorted and without repeats.
    fn linked(&self) -> BTreeMap<String, Vec<String>> {
        let (prefixes, _) = self.libraries();
        let links = self.types().into_iter().flat_map(|t| t.links());
        let pairs: BTreeSet<_> = links.filter_map(|h| Self::link(h, &prefixes)).collect();
        let pairs: Vec<(String, String)> = pairs.into_iter().collect();
        let libraries = |g: &[(String, String)]| g.iter().map(|p| p.1.clone()).collect();
        let groups = pairs.chunk_by(|a, b| a.0 == b.0);
        groups.map(|g| (g[0].0.clone(), libraries(g))).collect()
    }

    /// The names the read types show without a link that the package does not declare and that
    /// are no builtin, keyword or type parameter, sorted and without repeats.
    fn unlinked(&self, declared: &BTreeSet<&str>) -> Vec<String> {
        let linked = self.linked();
        let parameters = self.pages.iter().flat_map(DartPage::type_parameter_names);
        let parameters: BTreeSet<&str> = parameters.map(String::as_str).collect();
        let types = self.types();
        let names = types.iter().flat_map(|t| t.unlinked());
        let names: BTreeSet<&str> = names.map(String::as_str).collect();
        let known = |n: &str| {
            declared.contains(n)
                || linked.contains_key(n)
                || Types::builtin(n)
                || Self::KEYWORDS.split_whitespace().any(|k| k == n)
                || parameters.contains(n)
        };
        let names = names.into_iter().filter(|n| !known(n));
        names.map(String::from).collect()
    }

    /// The names of the package's declarations.
    pub(crate) fn declared(&self) -> BTreeSet<&str> {
        let declarations = self.declarations().into_iter().map(DartPage::name);
        let typedefs = self.typedefs().into_iter().map(|row| row.shown());
        declarations.chain(typedefs).collect()
    }

    /// The library-private names the public API shows without a link: each is only a stub.
    pub(crate) fn stubs(&self) -> Vec<String> {
        let unlinked = self.unlinked(&self.declared()).into_iter();
        unlinked.filter(|n| n.starts_with('_')).collect()
    }

    /// The libraries each type the pages name is declared in: the links the pages make, and the
    /// entry library for its classes and stubs that no link names.
    pub(crate) fn referenced(&self) -> BTreeMap<String, Vec<String>> {
        let linked = self.linked();
        let classes = self.declarations().into_iter();
        let classes = classes.filter(|page| page.kind() == PageKind::Declaration("class"));
        let names = classes.map(|page| page.name().to_string());
        let names = names
            .chain(self.stubs())
            .filter(|n| !linked.contains_key(n));
        let own: Vec<_> = names.map(|n| (n, vec![self.prefix()])).collect();
        linked.into_iter().chain(own).collect()
    }

    /// The notes the pages leave: skipped libraries and declarations, stubs, and the names that
    /// have no link.
    pub(crate) fn notes(&self) -> Vec<Unresolved> {
        let (_, skipped) = self.libraries();
        let others = self
            .pages
            .iter()
            .filter(|page| self.holds(page) == Some(false));
        let others = others.map(|page| {
            let reason = format!(
                "{} skipped: it belongs to library {}",
                page.name(),
                page.library()
            );
            Self::note(None, reason)
        });
        let unlinked = self.unlinked(&self.declared()).into_iter();
        let (private, public): (Vec<_>, Vec<_>) = unlinked.partition(|n| n.starts_with('_'));
        let private = private.into_iter().map(|n| {
            let reason = "library-private type named by the public API; not documented, so only a \
                          stub";
            Self::note(Some(format!("{}#{n}", self.prefix())), reason.into())
        });
        let public = public.into_iter().map(|n| {
            let reason = "has no link in the docs: unexported in this package or a dependency; \
                          origin unknown";
            Self::note(None, format!("type `{n}` {reason}"))
        });
        let all = skipped.into_iter().chain(others);
        all.chain(private).chain(public).collect()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "site.test.rs"]
mod tests;
