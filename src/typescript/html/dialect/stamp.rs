//! Writes the values read next to a declaration into an object entry's `extra`.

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
    entry.extra.insert("reason".into(), json!(reason));
    entry
}

/// Places an entry: its owner, visibility and modifiers.
pub(crate) fn place(
    e: &mut Entry<TsSig>,
    parent: Option<String>,
    visibility: Visibility,
    modifiers: Vec<String>,
) {
    e.extra.insert("parent".into(), json!(parent));
    e.extra.insert("visibility".into(), json!(visibility));
    e.extra.insert("modifiers".into(), json!(modifiers));
}

/// Stamps the doc comment of a declaration: text, deprecation, `@internal` and modifier tags.
pub(crate) fn stamp_doc(e: &mut Entry<TsSig>, d: &HtmlDoc) {
    e.docs = d.docs.clone();
    e.extra.insert("deprecated".into(), json!(d.deprecated));
    e.extra.insert("internal".into(), json!(d.internal));
    e.extra.insert("annotations".into(), json!(d.annotations));
}

/// Stamps the source location and the `Inherited from`-style notes of a declaration.
pub(crate) fn stamp_where(e: &mut Entry<TsSig>, location: &Option<Location>, notes: &[Note]) {
    e.extra.insert("location".into(), json!(location));
    for (key, label) in notes {
        e.extra.insert((*key).into(), json!(label));
    }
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
    };
    let mut entry = object(kind, name, path, vec![], sig);
    stamp_doc(&mut entry, &s.doc);
    stamp_where(&mut entry, &s.location, &s.relations);
    entry
}

/// A relation note as read: its extra key and the label it names.
pub(crate) type Note = (&'static str, String);
