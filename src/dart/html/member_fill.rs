//! Fills the entry of a member: the docs, badges and type parameters every member shares, and the
//! shapes of setters and fields.

use super::declared::setter_param;
use super::member_kind::Member;
use super::sig::{Param, ParamKind, Sig};
use super::summary::{doc_lines, is_deprecated, summary};
use super::typeparams::type_params_in;
use crate::base::html::Entry;
use scraper::ElementRef;

/// Adds what every member shares: its docs, deprecation, annotations, type parameters and the
/// static and abstract badges.
pub(super) fn fill_common(
    e: &mut Entry<Sig>,
    dt: ElementRef,
    dd: Option<ElementRef>,
    feats: &[String],
    generic: Option<ElementRef>,
    is_static: bool,
) {
    e.docs = summary(dd).map(|d| doc_lines(&d));
    e.sig.deprecated = is_deprecated(dt) || feats.iter().any(|f| f == "deprecated");
    e.labels = feats
        .iter()
        .filter(|f| matches!(f.as_str(), "protected" | "visibleForTesting" | "internal"))
        .cloned()
        .collect();
    if let Some(g) = generic {
        e.sig.type_params = type_params_in(g, ".type-parameter");
    }
    e.sig.flags.is_static = is_static;
    e.sig.flags.is_abstract = feats.iter().any(|f| f == "abstract");
}

/// Fills the one parameter of a setter, named by its declaration when one is known and typed by the
/// setter's arrow.
pub(super) fn fill_setter(e: &mut Entry<Sig>, decl: Option<&str>, name: &str, arrow: Option<&str>) {
    let pname = decl
        .and_then(|d| setter_param(d, name))
        .unwrap_or_else(|| "value".to_string());
    e.sig.params = Some(vec![Param {
        name: pname,
        kind: ParamKind::RequiredPositional,
        ty: arrow.map(String::from),
        default: None,
    }]);
}

/// Fills a field or a constant: its type and initializer, and its const, static, final and late
/// badges.
pub(super) fn fill_field(
    e: &mut Entry<Sig>,
    kind: Member,
    feats: &[String],
    arrow: Option<String>,
) {
    let full = arrow.unwrap_or_default();
    let (ty, init) = match full.split_once(" = ") {
        Some((t, i)) => (t.to_string(), Some(i.to_string())),
        None => (full, None),
    };
    let ty = ty.trim_start_matches("const ").trim().to_string();
    e.sig.ty = (!ty.is_empty()).then_some(ty);
    e.sig.init = init;
    if kind == Member::Constant {
        e.sig.flags.is_const = true;
        e.sig.flags.is_static = true;
    }
    e.sig.flags.is_final = feats.iter().any(|f| f == "final");
    e.sig.flags.is_late = feats.iter().any(|f| f == "late");
}
