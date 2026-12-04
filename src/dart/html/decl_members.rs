//! The members a declaration page lists in its summary sections, as entries of their kinds.

use super::super::json::Obj;
use super::context::Cx;
use super::declared::pair_setter;
use super::dom::sel;
use super::entries::{Sig, entry};
use super::member::member;
use super::member_kind::Member;
use super::summary::rows;
use crate::base::html::Entry;
use scraper::ElementRef;
use serde_json::{Value, json};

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
            let Some((m, mo)) = member(sec, dt, dd, name, cx) else {
                continue;
            };
            let enum_value = is_enum
                && m == Member::Constant
                && mo.get("type").and_then(Value::as_str) == Some(name);
            place_member(&mut out, m, mo, enum_value);
        }
    }
    out
}

/// Files one member as the entry of its kind.
fn place_member(out: &mut Vec<Entry<Sig>>, m: Member, mo: Obj, enum_value: bool) {
    match m {
        Member::Constructor => out.push(entry("constructor", mo)),
        Member::Method => out.push(entry("method", mo)),
        Member::Getter => out.push(entry("getter", mo)),
        Member::Setter => out.push(entry("setter", mo)),
        Member::Pair => {
            out.push(entry("setter", pair_setter(&mo)));
            out.push(entry("getter", mo));
        }
        Member::Field => out.push(entry("field", mo)),
        Member::Constant if enum_value => out.push(entry("constant", enum_constant(&mo))),
        Member::Constant => out.push(entry("field", mo)),
    }
}

/// The enum constant of a member: its name, docs, deprecation and annotations.
fn enum_constant(mo: &Obj) -> Obj {
    let mut c = Obj::new();
    c.insert("name".into(), mo.get("name").cloned().unwrap_or(json!("")));
    for key in ["doc", "deprecated", "annotations"] {
        if let Some(v) = mo.get(key) {
            c.insert(key.into(), v.clone());
        }
    }
    c
}
