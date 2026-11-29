//! Fills the dump object of a member: the docs, badges and type parameters every member shares, and
//! the shapes of setters and fields.

use super::super::json::Obj;
use super::declared::setter_param;
use super::member_kind::Member;
use super::summary::{doc_lines, is_deprecated, summary};
use super::typeparams::type_params_in;
use scraper::ElementRef;
use serde_json::{Value, json};

/// Adds what every member shares: its docs, deprecation, annotations, type parameters and the
/// static and abstract badges.
pub(super) fn fill_common(
    o: &mut Obj,
    dt: ElementRef,
    dd: Option<ElementRef>,
    feats: &[String],
    generic: Option<ElementRef>,
    is_static: bool,
) {
    if let Some(d) = summary(dd) {
        o.insert("doc".into(), json!(doc_lines(&d)));
    }
    if is_deprecated(dt) || feats.iter().any(|f| f == "deprecated") {
        o.insert("deprecated".into(), json!(true));
    }
    let anns: Vec<&String> = feats
        .iter()
        .filter(|f| matches!(f.as_str(), "protected" | "visibleForTesting" | "internal"))
        .collect();
    if !anns.is_empty() {
        o.insert("annotations".into(), json!(anns));
    }
    if let Some(g) = generic {
        let tps = type_params_in(g, ".type-parameter");
        if !tps.is_empty() {
            o.insert("typeParameters".into(), Value::Array(tps));
        }
    }
    if is_static {
        o.insert("static".into(), json!(true));
    }
    if feats.iter().any(|f| f == "abstract") {
        o.insert("abstract".into(), json!(true));
    }
}

/// Fills the one parameter of a setter, named by its declaration when one is known and typed by the
/// setter's arrow.
pub(super) fn fill_setter(o: &mut Obj, decl: Option<&str>, name: &str, arrow: Option<&str>) {
    let pname = decl
        .and_then(|d| setter_param(d, name))
        .unwrap_or_else(|| "value".to_string());
    let mut p = json!({"name": pname, "kind": "requiredPositional"});
    if let Some(t) = arrow {
        p["type"] = json!(t);
    }
    o.insert("parameters".into(), json!([p]));
}

/// Fills a field or a constant: its type and initializer, and its const, static, final and late
/// badges.
pub(super) fn fill_field(o: &mut Obj, kind: Member, feats: &[String], arrow: Option<String>) {
    let full = arrow.unwrap_or_default();
    let (ty, init) = match full.split_once(" = ") {
        Some((t, i)) => (t.to_string(), Some(i.to_string())),
        None => (full, None),
    };
    let ty = ty.trim_start_matches("const ").trim().to_string();
    if !ty.is_empty() {
        o.insert("type".into(), json!(ty));
    }
    if let Some(i) = init {
        o.insert("initializer".into(), json!(i));
    }
    if kind == Member::Constant {
        o.insert("const".into(), json!(true));
        o.insert("static".into(), json!(true));
    }
    for (badge, key) in [("final", "final"), ("late", "late")] {
        if feats.iter().any(|f| f == badge) {
            o.insert(key.into(), json!(true));
        }
    }
}
