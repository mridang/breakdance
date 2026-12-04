//! Rules for fields: a changed field type, a field that gains `final`, and a writable field that
//! becomes a read-only property.

use super::facts::Facts;
use super::hit::{Hit, at_new};
use super::relations::{grade_read, is_dynamic, is_record, ok_in, ok_out, undecided};
use crate::ir::vocab::SymbolKind;

/// An attribute whose type changes. A writable slot is read and written, so both directions must
/// hold; a read-only property only needs the readers to accept the value.
pub(super) fn field_changed_type(f: &Facts) -> Vec<Hit> {
    let mut out = Vec::new();
    for q in f.both() {
        let (Some(ot), Some(nt)) = (f.old.attrs.get(q), f.new.attrs.get(q)) else {
            continue;
        };
        if ot == nt {
            continue;
        }
        let detail = format!("{ot} -> {nt}");
        if f.new.is_read_only(q) {
            grade_read(f, q, ot, nt, &detail, &mut out);
            continue;
        }
        if is_record(ot) || is_record(nt) {
            out.push(at_new(f, q, detail));
        } else if !is_dynamic(ot)
            && !is_dynamic(nt)
            && !undecided(&f.hier, ot, nt)
            && !(ok_in(&f.hier, ot, nt) && ok_out(&f.hier, ot, nt))
        {
            out.push(at_new(f, q, detail));
        }
    }
    out
}

/// A public field gains `final`, so the code that assigns to it stops compiling.
pub(super) fn field_became_final(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            f.new.syms[*q].kind == Some(SymbolKind::Field)
                && f.new.has_mod(q, "final")
                && !f.old.has_mod(q, "final")
        })
        .map(|q| at_new(f, q, "final"))
        .collect()
}

/// A writable field becomes a getter-only property: code that assigns to it stops compiling. A
/// setter declared next to the getter (its own `name=` symbol) keeps the property writable.
pub(super) fn field_became_property(f: &Facts) -> Vec<Hit> {
    f.both()
        .into_iter()
        .filter(|q| {
            f.old.syms[*q].kind == Some(SymbolKind::Field)
                && f.new.syms[*q].kind == Some(SymbolKind::Property)
                && !f.old.has_mod(q, "final")
                && !f.old.has_mod(q, "const")
                && !f.new.has_mod(q, "set")
                && !f.new.syms.contains_key(&format!("{q}="))
        })
        .map(|q| at_new(f, q, "field -> read-only property"))
        .collect()
}
