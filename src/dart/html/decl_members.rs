//! The members a declaration page lists in its summary sections, filed under their dump lists.

use super::super::json::Obj;
use super::context::{Cx, arr};
use super::declared::pair_setter;
use super::dom::sel;
use super::member::member;
use super::member_kind::Member;
use super::summary::rows;
use scraper::ElementRef;
use serde_json::{Value, json};

/// Adds the members of every summary section of a declaration page to `o`. A constant of an enum
/// that is typed by the enum itself is an enum constant, and the other constants are fields.
pub(super) fn decl_members(main: ElementRef, name: &str, is_enum: bool, cx: &mut Cx, o: &mut Obj) {
    for s in main.select(&sel("section.summary")) {
        let Some(sec) = s.value().attr("id") else {
            continue;
        };
        for (dt, dd) in rows(s) {
            let Some((m, mo)) = member(sec, dt, dd, name, cx) else {
                continue;
            };
            let n = mo
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let enum_value = is_enum
                && m == Member::Constant
                && mo.get("type").and_then(Value::as_str) == Some(name);
            place_member(o, m, mo, &n, enum_value);
        }
    }
}

/// Files one member under its list in the declaration object `o`.
fn place_member(o: &mut Obj, m: Member, mo: Obj, n: &str, enum_value: bool) {
    match m {
        Member::Constructor => arr(o, "constructors", mo),
        Member::Method => arr(o, "methods", mo),
        Member::Getter => arr(o, "getters", mo),
        Member::Setter => arr(o, "setters", mo),
        Member::Pair => {
            arr(o, "setters", pair_setter(&mo));
            arr(o, "getters", mo);
        }
        Member::Field => arr(o, "fields", mo),
        Member::Constant if enum_value => enum_constant(o, n, &mo),
        Member::Constant => arr(o, "fields", mo),
    }
}

/// Adds an enum constant to the `constants` list of `o`. The constant keeps its docs, deprecation
/// and
/// annotations.
fn enum_constant(o: &mut Obj, n: &str, mo: &Obj) {
    let mut c = Obj::new();
    c.insert("name".into(), json!(n));
    for key in ["doc", "deprecated", "annotations"] {
        if let Some(v) = mo.get(key) {
            c.insert(key.into(), v.clone());
        }
    }
    let slot = o
        .entry("constants".to_string())
        .or_insert_with(|| json!([]));
    if let Some(a) = slot.as_array_mut() {
        a.push(Value::Object(c));
    }
}
