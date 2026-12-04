//! Reads one member row of a declaration page: its kind and its dump object.

use super::super::json::Obj;
use super::context::Cx;
use super::declared::declares;
use super::dom::sel;
use super::member_fill::{fill_common, fill_field, fill_setter};
use super::member_kind::{Member, member_kind};
use super::member_routine::fill_routine;
use super::summary::features;
use super::types::type_text;
use crate::base::html::{Source, has_class};
use scraper::ElementRef;
use serde_json::json;

/// Reads one member row, the `dt` and its `dd`, of the section `sec` of the declaration `owner`.
/// A row that is inherited, or that an extension provides, belongs to another declaration and gives
/// nothing.
pub(super) fn member(
    sec: &str,
    dt: ElementRef,
    dd: Option<ElementRef>,
    owner: &str,
    cx: &mut Cx,
) -> Option<(Member, Obj)> {
    let borrowed = dd.is_some_and(|d| {
        has_class(&d, "inherited") || d.select(&sel(".from-extension")).next().is_some()
    });
    if has_class(&dt, "inherited") || borrowed {
        return None;
    }
    let feats = features(dt, dd);
    let id = dt.value().attr("id").unwrap_or("");
    let name_el = dt.select(&sel(".name")).next()?;
    let shown = Source::Text.read(name_el);
    let (sig, generic) = member_signatures(dt);
    let ret = dt
        .select(&sel(".returntype"))
        .next()
        .map(|r| type_text(r, cx));
    let is_static = sec.starts_with("static") || feats.iter().any(|f| f == "static");
    let arrow_mark = sig.and_then(|s| Source::Text.read(s).chars().next());
    let decl = cx
        .member_decl
        .get(&(owner.to_string(), shown.clone()))
        .cloned();
    let declares_get = decl.as_deref().is_some_and(|d| declares(d, "get", &shown));
    let kind = member_kind(sec, &feats, arrow_mark, decl.is_some(), declares_get);
    let name = match kind {
        Member::Constructor => id.rsplit('.').next().unwrap_or("new").to_string(),
        _ => shown.trim_start_matches("operator ").trim().to_string(),
    };
    let mut o = Obj::new();
    o.insert("name".into(), json!(name));
    let arrow = sig
        .filter(|_| {
            matches!(
                kind,
                Member::Getter | Member::Setter | Member::Pair | Member::Field | Member::Constant
            )
        })
        .map(|s| type_text(s, cx))
        .filter(|t| !t.is_empty());
    fill_common(&mut o, dt, dd, &feats, generic, is_static);
    match kind {
        Member::Setter => fill_setter(&mut o, decl.as_deref(), &name, arrow.as_deref()),
        Member::Constructor | Member::Method | Member::Getter | Member::Pair => {
            fill_routine(&mut o, kind, owner, sig, ret, arrow, &feats, cx)
        }
        Member::Field | Member::Constant => fill_field(&mut o, kind, &feats, arrow),
    }
    Some((kind, o))
}

/// The member's own signature, and its generic signature (`<R extends Object>`) when it has one.
/// Signatures nested in a type (`Map<K, T>`) are not the member's own.
fn member_signatures(dt: ElementRef) -> (Option<ElementRef>, Option<ElementRef>) {
    let sigs: Vec<ElementRef> = dt
        .select(&sel(".signature"))
        .filter(|s| {
            !s.ancestors()
                .filter_map(ElementRef::wrap)
                .any(|a| has_class(&a, "signature"))
        })
        .collect();
    let sig = sigs
        .iter()
        .copied()
        .find(|s| {
            Source::Text.read(*s).starts_with('(') || s.select(&sel(".parameter")).next().is_some()
        })
        .or_else(|| sigs.last().copied());
    let generic = sigs
        .iter()
        .copied()
        .find(|s| Source::Text.read(*s).starts_with('<'));
    (sig, generic)
}
