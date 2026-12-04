//! The members a declaration page lists in its summary sections, as entries of their kinds.

use super::context::Cx;
use super::declared::{enum_constant, pair_setter};
use super::dom::sel;
use super::member::member;
use super::member_kind::Member;
use super::sig::Sig;
use super::summary::rows;
use crate::base::html::Entry;
use scraper::ElementRef;

/// The members of every summary section of a declaration page, in row order. A constant of an
/// enum that is typed by the enum itself is an enum constant, and the other constants are fields.
pub(super) fn decl_members(
    main: ElementRef,
    name: &str,
    is_enum: bool,
    cx: &mut Cx,
) -> Vec<Entry<Sig>> {
    let mut out = vec![];
    for s in main.select(&sel("section.summary")) {
        let Some(sec) = s.value().attr("id") else {
            continue;
        };
        for (dt, dd) in rows(s) {
            let Some((m, e)) = member(sec, dt, dd, name, cx) else {
                continue;
            };
            let enum_value = is_enum && m == Member::Constant && e.sig.ty.as_deref() == Some(name);
            place_member(&mut out, m, e, enum_value);
        }
    }
    out
}

/// Files one member as the entry of its kind.
fn place_member(out: &mut Vec<Entry<Sig>>, m: Member, mut e: Entry<Sig>, enum_value: bool) {
    match m {
        Member::Constructor => e.kind = "constructor",
        Member::Method => e.kind = "method",
        Member::Getter => e.kind = "getter",
        Member::Setter => e.kind = "setter",
        Member::Pair => {
            e.kind = "getter";
            out.push(pair_setter(&e));
        }
        Member::Field => e.kind = "field",
        Member::Constant if enum_value => e = enum_constant(&e),
        Member::Constant => e.kind = "field",
    }
    out.push(e);
}
