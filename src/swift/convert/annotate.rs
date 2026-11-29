//! The facts a symbol record carries beside its declaration: docs, deprecation, the internal flag
//! and the raw tool output kept in the extension map.

use super::deprecation::deprecation;
use super::text::norm;
use crate::model::Symbol;
use crate::swift::dump::Sym;
use serde_json::{Value, json};

/// Records the doc comment, the internal flag, the deprecation and the raw fields of a symbol.
///
/// The internal flag is set for special-purpose interface symbols and for names that start with
/// `_`. The raw symbol, its USR, its kind and its access level go into the extension map as they
/// were written, next to the normalised declaration text.
pub(crate) fn annotate(s: &Sym, name: &str, text: &str, kid: &str, sym: &mut Symbol) {
    sym.docs = s.doc.as_ref().map(|d| {
        d.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    });
    sym.internal = s.spi == Some(true) || name.starts_with('_');
    sym.deprecated = deprecation(&s.availability);
    if !s.availability.is_empty() {
        sym.ext
            .insert("availability".into(), Value::Array(s.availability.clone()));
    }
    sym.ext.insert("swift_symbol".into(), s.raw.clone());
    sym.ext.insert("usr".into(), json!(s.identifier.precise));
    sym.ext.insert("swift_kind".into(), json!(kid));
    sym.ext.insert("access_level".into(), json!(s.access));
    sym.ext.insert("declaration".into(), json!(norm(text)));
    if let Some(e) = &s.ext_info {
        if let Some(m) = &e.module {
            sym.ext.insert("extended_module".into(), json!(m));
        }
        if let Some(t) = &e.type_kind {
            sym.ext.insert("extended_type_kind".into(), json!(t));
        }
    }
}
