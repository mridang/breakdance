//! Reads one declaration page (a class, mixin, enum, extension or extension type) into an entry.

use super::context::Context;
use super::doc_lines::DocLines;
use super::node::Node;
use crate::base::html::Entry;
use crate::languages::dart::package::{Kind, Sig, TypeParam};

/// A declaration's page: its main content, its kind, its name, the library it belongs to and the
/// directory of that library's page.
pub(crate) struct DeclPage<'a> {
    main: Node<'a>,
    kind: Kind,
    name: String,
    library: String,
    dir: String,
}

impl<'a> DeclPage<'a> {
    const TYPE_PARAM: &'static str = "h1 .type-parameter";

    /// The page of a declaration of `kind` named `name` in `library`, under the directory `dir`.
    pub(crate) fn new(
        main: Node<'a>,
        kind: Kind,
        name: String,
        library: String,
        dir: String,
    ) -> Self {
        Self {
            main,
            kind,
            name,
            library,
            dir,
        }
    }

    /// The main content the declaration is read from.
    pub(crate) fn node(&self) -> Node<'a> {
        self.main
    }

    /// The kind of the declaration.
    pub(crate) fn kind(&self) -> Kind {
        self.kind
    }

    /// The name of the declaration.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The library the declaration belongs to.
    pub(crate) fn library(&self) -> &str {
        &self.library
    }

    /// The directory of the library page that documents the declaration.
    pub(crate) fn dir(&self) -> &str {
        &self.dir
    }

    /// The declaration as an entry, with its docs, modifiers, type parameters, supertypes and the
    /// entries of its summary rows as members.
    pub(crate) fn entry(&self, cx: &mut Context) -> Entry<Sig> {
        let mut e = self.kind.entry(&self.name);
        e.sig.type_params = TypeParam::read_in(&self.main, Self::TYPE_PARAM);
        cx.tparams = e.sig.type_params.iter().map(|t| t.name.clone()).collect();
        e.docs = self.docs().map(|d| DocLines::new(&d).render());
        e.labels = self.modifiers();
        self.inherit(&mut e, cx);
        e.members = self.members(cx);
        e
    }
}
