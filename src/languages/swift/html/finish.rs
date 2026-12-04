//! The facts that only HTML input lacks, recorded on the snapshot after it is built.

use crate::languages::swift::ext;
use crate::model::Snapshot;

/// What the rendered pages cannot say, attached to the first symbol as `ext["html_gaps"]`.
const GAPS: &[&str] = &[
    "usr: pages carry no USRs; ids and identifiers are html keys (Module/Path/member)",
    "type references: no preciseIdentifier, so cross-module type origins are by name only",
    "access level: DocC pages document public symbols; accessLevel is inferred as public",
    "attributes: only those DocC renders (@frozen, @discardableResult); @inlinable and @_spi are \
    absent",
    "default implementations: not in the declaration or relationships (only a section link)",
    "docs: rendered prose only; markdown and code spans are flattened, parameter docs dropped",
    "deprecation message: not read; the badge alone marks a symbol unconditionally deprecated",
    "requirement-of: the Required badge only; the protocol is the parent page",
];

/// The HTML-only facts of a finished snapshot.
pub(crate) struct Finish;

impl Finish {
    /// Turns the HTML-only facts into ext entries: the synthetic identifier becomes `html_key`
    /// (there is no USR), and the gap list goes on the first symbol.
    pub(crate) fn apply(snap: &mut Snapshot) {
        for sym in &mut snap.symbols {
            if let Some(usr) = sym.ext.remove("usr") {
                let key = usr.as_str().unwrap_or_default().trim_start_matches("html:");
                sym.ext.insert("html_key".into(), ext::text(key));
            }
        }
        if let Some(first) = snap.symbols.first_mut() {
            let gaps = ext::array(GAPS.iter().map(|g| ext::text(g)));
            first.ext.insert("html_gaps".into(), gaps);
        }
    }
}
