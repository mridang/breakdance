//! Fills the dump object of a callable member: a method, a constructor, a getter or a getter of a
//! pair.

use super::super::json::Obj;
use super::context::Cx;
use super::member_kind::Member;
use super::params::params;
use scraper::ElementRef;
use serde_json::{Value, json};

/// Fills the parameters and return type of a callable member. A constructor returns its owner, and
/// is a factory when its badges say so.
pub(super) fn fill_routine(
    o: &mut Obj,
    kind: Member,
    owner: &str,
    sig: Option<ElementRef>,
    ret: Option<String>,
    arrow: Option<String>,
    feats: &[String],
    cx: &mut Cx,
) {
    let ps = sig.map(|s| params(s, cx)).unwrap_or_default();
    o.insert("parameters".into(), Value::Array(ps));
    let returns = if kind == Member::Constructor {
        Some(owner.to_string())
    } else {
        ret.or(arrow)
    };
    if let Some(r) = returns {
        o.insert("returnType".into(), json!(r));
    }
    if kind == Member::Constructor {
        let ck = if feats.iter().any(|f| f == "factory") {
            "factory"
        } else {
            "generative"
        };
        o.insert("ctorKind".into(), json!(ck));
    }
}
