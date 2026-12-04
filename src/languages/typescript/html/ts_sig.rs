//! The TypeScript data of an object entry: the parsed signature and what was read next to it.

use super::relation::RelationNote;
use super::sig_text::SigText;
use super::super_ref::SuperRef;
use crate::model::{Deprecation, Location, Visibility};

/// What one object entry carries: the parsed signature, its placement, doc tags and location.
#[derive(Default)]
pub(crate) struct TsSig {
    pub(crate) sig: SigText,
    /// `name = value` parameter defaults, read from the signature's description.
    pub(crate) defaults: Vec<(String, String)>,
    pub(crate) parent: Option<String>,
    pub(crate) visibility: Option<Visibility>,
    pub(crate) modifiers: Vec<String>,
    pub(crate) deprecated: Option<Deprecation>,
    pub(crate) internal: bool,
    pub(crate) annotations: Vec<String>,
    pub(crate) location: Option<Location>,
    /// `Inherited from`-style notes: the relation and the label it names.
    pub(crate) notes: Vec<RelationNote>,
    pub(crate) supertypes: Vec<SuperRef>,
    /// `get`, `set` or `get/set` on a property merged from accessors.
    pub(crate) accessor: Option<&'static str>,
    /// The package title of the page, on every entry of the page.
    pub(crate) package: Option<String>,
    /// Why an unresolved note could not be read into a symbol.
    pub(crate) reason: Option<String>,
}

impl TsSig {
    /// Places the entry: its owner, visibility and modifiers.
    pub(crate) fn place(
        &mut self,
        parent: Option<String>,
        visibility: Visibility,
        modifiers: Vec<String>,
    ) {
        self.parent = parent;
        self.visibility = Some(visibility);
        self.modifiers = modifiers;
    }

    /// Stamps the source location and the relation notes of a declaration.
    pub(crate) fn stamp_where(&mut self, location: Option<Location>, notes: Vec<RelationNote>) {
        self.location = location;
        self.notes = notes;
    }
}
