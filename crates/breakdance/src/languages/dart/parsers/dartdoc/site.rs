//! The pages of one package, and what they say together: the libraries dartdoc documents, the
//! declarations and members each one holds, the source each member's page declares and where its
//! source link points, and the types the read pages name, linked or not. A snapshot holds every
//! public library the pages document. A library's declarations take that library's file as their
//! id prefix, so an id is unique across the package, and a declaration that several libraries
//! export is written once, under the library that declares it.

use super::item::{Item, Place};
use super::page::{DartPage, PageKind, Row, TypeText};
use crate::languages::dart::parser::Generator;
use crate::languages::dart::types::Types;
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
    /// The entry library's file, which the entry library's id prefix names.
    file: String,
    /// The id prefix of each library directory's declarations, as `package:<package>/<file>`.
    prefixes: BTreeMap<String, String>,
    /// The source each member's page shows, by (owner, name); the first page of a member wins.
    sources: BTreeMap<(String, String), String>,
    /// The members whose own page heading says `abstract`, by (owner, name). The class page's
    /// summary row does not carry that badge for a method, so the member's page is the source.
    abstracts: BTreeSet<(String, String)>,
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

    /// Reads the pages of one package: the library pages and a page per declaration and member.
    pub(crate) fn read(texts: &[&str]) -> Result<Self> {
        if texts.is_empty() {
            bail!("no dart HTML pages given");
        }
        let pages: Vec<DartPage> = texts
            .iter()
            .map(|text| match Generator::of(text) {
                Generator::Dartdoc => DartPage::read(text),
            })
            .collect();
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
        let file = entry
            .entry_file()
            .map_or_else(|| format!("{}.dart", entry.name()), String::from);
        let prefixes = Self::prefixes_of(&libraries, &package);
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
        let abstracts = members
            .clone()
            .filter(|page| {
                page.heading_words()
                    .split_whitespace()
                    .any(|w| w == "abstract")
            })
            .map(|page| (page.owner().into(), page.member_name().into()))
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
            file,
            prefixes,
            sources,
            abstracts,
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

    /// The id prefix of each library directory. A library belongs to the package its page names,
    /// falling back to `package` when the page names none. The first library of each package is
    /// that package's entry library: its declarations take the entry file as their prefix, and
    /// every other library takes its own name.
    fn prefixes_of(libraries: &[&DartPage], package: &str) -> BTreeMap<String, String> {
        let owned: Vec<(String, &DartPage)> = libraries
            .iter()
            .map(|page| {
                let owner = page.package().filter(|p| !p.is_empty()).unwrap_or(package);
                (owner.to_string(), *page)
            })
            .collect();
        // Collected in reverse so that the first library of each package is the one kept.
        let entries: BTreeMap<&str, (&str, String)> = owned
            .iter()
            .rev()
            .map(|(owner, page)| (owner.as_str(), Self::entry_of(page)))
            .collect();
        owned
            .iter()
            .map(|(owner, page)| {
                let prefix = match entries.get(owner.as_str()) {
                    Some((dir, file)) if *dir == page.dir() => format!("package:{owner}/{file}"),
                    _ => format!("package:{owner}/{}.dart", page.name()),
                };
                (page.dir().to_string(), prefix)
            })
            .collect()
    }

    /// The directory of a library and the file its declarations' prefix names: its entry file, or
    /// its own name as a Dart file.
    fn entry_of(page: &DartPage) -> (&str, String) {
        let file = page
            .entry_file()
            .map_or_else(|| format!("{}.dart", page.name()), String::from);
        (page.dir(), file)
    }

    /// Every library page, the entry library first.
    pub(crate) fn libraries(&self) -> Vec<&DartPage> {
        Self::libraries_of(&self.pages, &self.package)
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

    /// The id prefix of the declarations of the library in `dir`: the entry library's, or a
    /// library's own `package:<package>/<name>.dart`, named by its heading. The directory is not
    /// used: dartdoc names a library without a `library` directive after its absolute path.
    pub(crate) fn prefix_of(&self, dir: &str) -> String {
        let fallback = || format!("package:{}/{dir}.dart", self.package);
        self.prefixes.get(dir).cloned().unwrap_or_else(fallback)
    }

    /// The id of the declaration or typedef `name` of the library in `dir`.
    pub(crate) fn id(&self, dir: &str, name: &str) -> String {
        format!("{}#{name}", self.prefix_of(dir))
    }

    /// The source a member's page shows for the member `name` of `owner`.
    pub(crate) fn source(&self, owner: &str, name: &str) -> Option<&str> {
        let key = (owner.to_string(), name.to_string());
        self.sources.get(&key).map(String::as_str)
    }

    /// True when the member `name` of `owner` has a page whose heading says `abstract`.
    pub(crate) fn is_abstract(&self, owner: &str, name: &str) -> bool {
        self.abstracts
            .contains(&(owner.to_string(), name.to_string()))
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

    /// Where the entry library is, and whether that is derived rather than linked: its page's
    /// source link, else the file its breadcrumb names under `lib/`, with no line.
    pub(crate) fn library_location(&self) -> (Location, bool) {
        let derived = || Location {
            linked: false,
            file: format!("lib/{}", self.file),
            line: None,
        };
        match &self.located {
            Some(location) => (location.clone(), false),
            None => (derived(), true),
        }
    }

    /// The declaration pages of every library, in page order.
    pub(crate) fn declarations(&self) -> Vec<&DartPage> {
        let pages = self.pages.iter();
        pages
            .filter(|page| matches!(page.kind(), PageKind::Declaration(_)))
            .collect()
    }

    /// The members a library's summary rows declare, in row order: its functions, variables and
    /// constants.
    pub(crate) fn top_level_of<'a>(&'a self, page: &'a DartPage) -> Vec<Item<'a>> {
        let rows = page.rows().into_iter();
        let rows =
            rows.filter(|row| matches!(row.section, "functions" | "properties" | "constants"));
        rows.flat_map(|row| Item::of(row, page.name(), self, Place::Library))
            .collect()
    }

    /// The typedef rows of a library page.
    pub(crate) fn typedefs_of(page: &DartPage) -> Vec<Row<'_>> {
        let rows = page.rows().into_iter();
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
        let libraries = self.libraries().into_iter();
        let typedefs = libraries.clone().flat_map(Self::typedefs_of);
        let typedefs = typedefs.flat_map(|row| row.first_signature());
        let labels = ["Inheritance", "Implemented types", "Mixed in types"];
        let labels = labels.into_iter().chain(["Superclass constraints"]);
        let supers = declarations.iter().flat_map(|page| {
            let lists = labels.clone().map(|label| page.supers(label).concat());
            lists.collect::<Vec<_>>().concat()
        });
        let tops = libraries.flat_map(|page| self.top_level_of(page));
        let items = tops.chain(members);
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

    /// Groups (name, library) pairs, sorted, into each name with its libraries.
    fn group(pairs: BTreeSet<(String, String)>) -> BTreeMap<String, Vec<String>> {
        let pairs: Vec<(String, String)> = pairs.into_iter().collect();
        let groups = pairs.chunk_by(|a, b| a.0 == b.0);
        let libraries = |g: &[(String, String)]| g.iter().map(|p| p.1.clone()).collect();
        groups.map(|g| (g[0].0.clone(), libraries(g))).collect()
    }

    /// The (name, library) pairs the type links name, without repeats.
    fn link_pairs(&self) -> BTreeSet<(String, String)> {
        let links = self.types().into_iter().flat_map(|t| t.links());
        links
            .filter_map(|h| Self::link(h, &self.prefixes))
            .collect()
    }

    /// The libraries each linked type name is declared in, sorted and without repeats.
    fn linked(&self) -> BTreeMap<String, Vec<String>> {
        Self::group(self.link_pairs())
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

    /// The names of the package's declarations and typedefs.
    pub(crate) fn declared(&self) -> BTreeSet<&str> {
        let declarations = self.declarations().into_iter().map(DartPage::name);
        let typedefs = self.libraries().into_iter().flat_map(Self::typedefs_of);
        let typedefs = typedefs.map(|row| row.shown());
        declarations.chain(typedefs).collect()
    }

    /// The ids of the package's declarations and typedefs, each under its library's prefix.
    pub(crate) fn declared_ids(&self) -> Vec<String> {
        let declarations = self.declarations().into_iter();
        let declarations = declarations.map(|page| self.id(page.dir(), page.name()));
        let typedefs = self.libraries().into_iter().flat_map(|page| {
            let rows = Self::typedefs_of(page).into_iter();
            rows.map(move |row| self.id(page.dir(), row.shown()))
        });
        declarations.chain(typedefs).collect()
    }

    /// The library-private names the public API shows without a link: each is only a stub.
    pub(crate) fn stubs(&self) -> Vec<String> {
        let unlinked = self.unlinked(&self.declared()).into_iter();
        unlinked.filter(|n| n.starts_with('_')).collect()
    }

    /// The libraries each type the pages name is declared in: the links the pages make, and the
    /// library of each class that no link names. A library-private stub is the entry library's.
    pub(crate) fn referenced(&self) -> BTreeMap<String, Vec<String>> {
        let linked = self.link_pairs();
        let linked_names: BTreeSet<String> = linked.iter().map(|p| p.0.clone()).collect();
        let classes = self.declarations().into_iter();
        let classes = classes.filter(|page| page.kind() == PageKind::Declaration("class"));
        let classes = classes.map(|page| (page.name().to_string(), self.prefix_of(page.dir())));
        let stubs = self.stubs().into_iter().map(|n| (n, self.prefix()));
        let own = classes.chain(stubs);
        let own = own.filter(|(n, _)| !linked_names.contains(n));
        Self::group(linked.into_iter().chain(own).collect())
    }

    /// The notes the pages leave: library-private stubs, and the names that have no link.
    pub(crate) fn notes(&self) -> Vec<Unresolved> {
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
        private.chain(public).collect()
    }

    /// A note the pages leave, on a symbol or on none.
    fn note(symbol: Option<String>, reason: String) -> Unresolved {
        Unresolved { symbol, reason }
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "site.test.rs"]
mod tests;
