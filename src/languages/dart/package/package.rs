//! The package a set of `dart doc` pages documents: its entry library's declarations, members and
//! the libraries its referenced types come from.

use super::{Sig, Stub};
use crate::base::html::Entry;
use std::collections::BTreeMap;

/// One package: the entries of its entry library, filed by section. `referenced` maps each type
/// name the pages name to the libraries that declare it.
pub(crate) struct Package {
    pub(crate) name: String,
    pub(crate) entry_file: String,
    pub(crate) classes: Vec<Entry<Sig>>,
    pub(crate) mixins: Vec<Entry<Sig>>,
    pub(crate) enums: Vec<Entry<Sig>>,
    pub(crate) extensions: Vec<Entry<Sig>>,
    pub(crate) extension_types: Vec<Entry<Sig>>,
    pub(crate) typedefs: Vec<Entry<Sig>>,
    pub(crate) hidden: Vec<Stub>,
    pub(crate) functions: Vec<Entry<Sig>>,
    pub(crate) getters: Vec<Entry<Sig>>,
    pub(crate) setters: Vec<Entry<Sig>>,
    pub(crate) variables: Vec<Entry<Sig>>,
    pub(crate) referenced: BTreeMap<String, Vec<String>>,
}

impl Package {
    /// An empty package named `name` whose entry library is the file `entry_file`.
    pub(crate) fn new(name: &str, entry_file: &str) -> Self {
        Self {
            name: name.to_string(),
            entry_file: entry_file.to_string(),
            classes: vec![],
            mixins: vec![],
            enums: vec![],
            extensions: vec![],
            extension_types: vec![],
            typedefs: vec![],
            hidden: vec![],
            functions: vec![],
            getters: vec![],
            setters: vec![],
            variables: vec![],
            referenced: BTreeMap::new(),
        }
    }

    /// The id prefix of the entry library's declarations: `package:<name>/<entry file>`.
    pub(crate) fn prefix(&self) -> String {
        format!("package:{}/{}", self.name, self.entry_file)
    }
}
