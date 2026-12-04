//! Fills the entry of a callable member: a method, a constructor, a getter or a getter of a pair.

use super::context::Cx;
use super::member_kind::Member;
use super::params::params;
use super::sig::{Ctor, Sig};
use crate::base::html::Entry;
use scraper::ElementRef;

/// Fills the parameters and return type of a callable member. A constructor returns its owner, and
/// is a factory when its badges say so.
pub(super) fn fill_routine(
    e: &mut Entry<Sig>,
    kind: Member,
    owner: &str,
    sig: Option<ElementRef>,
    ret: Option<String>,
    arrow: Option<String>,
    feats: &[String],
    cx: &mut Cx,
) {
    e.sig.params = Some(sig.map(|s| params(s, cx)).unwrap_or_default());
    e.sig.returns = if kind == Member::Constructor {
        Some(owner.to_string())
    } else {
        ret.or(arrow)
    };
    if kind == Member::Constructor {
        e.sig.ctor = Some(if feats.iter().any(|f| f == "factory") {
            Ctor::Factory
        } else {
            Ctor::Generative
        });
    }
}
