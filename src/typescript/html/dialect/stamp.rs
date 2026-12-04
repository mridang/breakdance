//! Writes the values read next to a declaration into an object entry's `TsSig`.

use super::*;

/// An object entry named by `name` rather than by the last segment of its path.
pub(crate) fn object(
    kind: &'static str,
    name: &str,
    path: String,
    labels: Vec<String>,
    sig: TsSig,
) -> Entry<TsSig> {
    let mut entry = Entry::new(kind, path, labels, sig);
    entry.name = name.to_string();
    entry
}

/// An unresolved note: a page or member the reader could not turn into a symbol.
pub(crate) fn note(path: &str, reason: &str) -> Entry<TsSig> {
    let mut entry = object("unresolved", path, path.into(), vec![], TsSig::default());
    entry.sig.reason = Some(reason.to_string());
    entry
}

/// Places an entry: its owner, visibility and modifiers.
pub(crate) fn place(
    e: &mut Entry<TsSig>,
    parent: Option<String>,
    visibility: Visibility,
    modifiers: Vec<String>,
) {
    e.sig.parent = parent;
    e.sig.visibility = Some(visibility);
    e.sig.modifiers = modifiers;
}

/// Stamps the doc comment of a declaration: text, deprecation, `@internal` and modifier tags.
pub(crate) fn stamp_doc(e: &mut Entry<TsSig>, d: &HtmlDoc) {
    e.docs = d.docs.clone();
    e.sig.deprecated = d.deprecated.clone();
    e.sig.internal = d.internal;
    e.sig.annotations = d.annotations.clone();
}

/// Stamps the source location and the `Inherited from`-style notes of a declaration.
pub(crate) fn stamp_where(e: &mut Entry<TsSig>, location: &Option<Location>, notes: &[Note]) {
    e.sig.location = location.clone();
    e.sig.notes = notes.to_vec();
}

/// An entry for one signature read from a member section or a function page.
pub(crate) fn sig_object(
    kind: &'static str,
    name: &str,
    path: String,
    s: SigEntry,
) -> Entry<TsSig> {
    let sig = TsSig {
        sig: s.sig,
        defaults: s.defaults,
        ..Default::default()
    };
    let mut entry = object(kind, name, path, vec![], sig);
    stamp_doc(&mut entry, &s.doc);
    stamp_where(&mut entry, &s.location, &s.relations);
    entry
}

/// A relation note as read: its relation key and the label it names.
pub(crate) type Note = (&'static str, String);
