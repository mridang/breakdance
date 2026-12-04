//! Reads the `dart doc` pages of one package into the typed package the symbol builder reads, with
//! the notes for what the pages leave out.

use super::context::Context;
use super::dialect::Dart;
use super::doc::Doc;
use super::exports::exported_decls;
use super::libraries::Library;
use super::node::Node;
use super::page_kind::PageKind;
use crate::base::html::{Page, Reader};
use crate::languages::dart::package::{MemberSources, Package};
use crate::model::Unresolved;
use anyhow::{Result, anyhow, bail};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Reads the pages of one package. The inputs are the library page and one page per declaration
/// and member.
pub(crate) struct Site;

impl Site {
    /// Reads the pages into the package and the notes for what they could not read. Fails when the
    /// pages name no package, or hold no library page.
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
        let lib_dir = entry.dir.clone();
        let entry_file = entry
            .entry
            .clone()
            .unwrap_or_else(|| format!("{lib_name}.dart"));
        let mut pkg = Package::new(&package, &entry_file);
        let prefix = pkg.prefix();
        let mut notes = vec![];
        let mut cx = Context {
            package: package.clone(),
            libs: BTreeMap::new(),
            refs: BTreeMap::new(),
            unlinked: BTreeSet::new(),
            tparams: BTreeSet::new(),
            member_decl: BTreeMap::new(),
            lib: lib_name.clone(),
            exported: exported_decls(&docs, &kinds, &lib_dir),
        };
        cx.register_libraries(&libraries, &lib_name, &prefix, &mut notes);
        cx.collect_member_decls(&kinds);
        let reader = Reader {
            dialect: Dart {
                cx: RefCell::new(cx),
                notes: RefCell::new(vec![]),
                lib_name: lib_name.clone(),
                lib_dir,
                prefix: prefix.clone(),
                single: libraries.len() == 1,
            },
        };
        let mut sources = MemberSources::default();
        for page in &parsed {
            for e in reader.objects(page)? {
                pkg.file(e, &mut sources);
            }
        }
        let Dart {
            cx, notes: read, ..
        } = reader.dialect;
        let cx = cx.into_inner();
        notes.extend(read.into_inner());
        pkg.attach(&sources, &lib_name);
        cx.unlinked_notes(&mut pkg, &docs, &prefix, &mut notes);
        pkg.referenced = cx.referenced(&pkg, &prefix);
        Ok((pkg, notes))
    }
}
