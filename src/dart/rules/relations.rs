//! The type relations the rules grade changes with: the Cozo prelude (`tname`, `tnull`, `ok_in`,
//! `ok_out`) and the former diff engine's decisions on top.

use super::facts::Facts;
use super::hier::Hier;
use super::hit::{Hit, at_new};

/// The simple name of a written type: without a trailing `?` and without generic arguments.
pub fn tname(text: &str) -> String {
    let unmarked = text.strip_suffix('?').unwrap_or(text);
    unmarked.split('<').next().unwrap_or(unmarked).to_string()
}

/// A type text that admits null: a trailing `?`, `dynamic` or `Null`.
pub fn tnull(text: &str) -> bool {
    text.ends_with('?') || text == "dynamic" || text == "Null"
}

/// A record type, written with a leading parenthesis.
pub(super) fn is_record(text: &str) -> bool {
    text.trim_start().starts_with('(')
}

/// A type text that mentions `dynamic`.
pub(super) fn is_dynamic(text: &str) -> bool {
    text.contains("dynamic")
}

/// A value of type `ot` may be passed where `nt` is expected (a parameter, or a field written to).
pub(super) fn ok_in(h: &Hier, ot: &str, nt: &str) -> bool {
    let (on, nn) = (tname(ot), tname(nt));
    if nn == "dynamic" {
        return true;
    }
    if ot == "dynamic" && nt == "Object?" {
        return true;
    }
    if tnull(ot) && !tnull(nt) {
        return false;
    }
    on == nn || h.is_subn(&on, &nn)
}

/// A value read where `ot` was declared is still accepted as `nt` (a return, or a field read).
pub(super) fn ok_out(h: &Hier, ot: &str, nt: &str) -> bool {
    let (on, nn) = (tname(ot), tname(nt));
    if on == "dynamic" && nn != "dynamic" {
        return true;
    }
    if tnull(nt) && !tnull(ot) {
        return false;
    }
    on == nn || h.is_subn(&nn, &on)
}

/// True when the snapshot cannot settle the change: a function type, or a name that is neither
/// a builtin nor a class declared in either snapshot (a type parameter, an external type).
pub(super) fn undecided(h: &Hier, ot: &str, nt: &str) -> bool {
    if [ot, nt]
        .iter()
        .any(|t| t.contains("Function") || t.contains("->"))
    {
        return true;
    }
    let (a, b) = (tname(ot), tname(nt));
    a != b && !(h.known.contains(&a) && h.known.contains(&b))
}

/// Grades a return or a read-only attribute: records are breaking; otherwise the value must
/// still be accepted by the readers.
pub(super) fn grade_read(f: &Facts, q: &str, ot: &str, nt: &str, detail: &str, out: &mut Vec<Hit>) {
    if is_record(ot) || is_record(nt) {
        out.push(at_new(f, q, detail));
    } else if !undecided(&f.hier, ot, nt) && !ok_out(&f.hier, ot, nt) {
        out.push(at_new(f, q, detail));
    }
}
