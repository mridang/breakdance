//! Fills the signature of a callable member, and the type, initializer and badges of a field or a
//! constant.

use super::context::Context;
use super::member_kind::MemberKind;
use super::signature::Signature;
use crate::base::html::Entry;
use crate::languages::dart::package::{Ctor, Sig};

/// The inputs of a callable member: its kind, owner, signature, return type, arrow and badges.
pub(super) struct Routine<'r, 'a> {
    pub(super) kind: MemberKind,
    pub(super) owner: &'r str,
    pub(super) sig: Option<Signature<'a>>,
    pub(super) ret: Option<String>,
    pub(super) arrow: Option<String>,
    pub(super) feats: &'r [String],
}

impl Routine<'_, '_> {
    /// Fills the parameters and return type of a callable. A constructor returns its owner, and is
    /// a factory when its badges say so.
    pub(super) fn fill(self, e: &mut Entry<Sig>, cx: &mut Context) {
        e.sig.params = Some(self.sig.map(|s| s.params(cx)).unwrap_or_default());
        e.sig.returns = if self.kind == MemberKind::Constructor {
            Some(self.owner.to_string())
        } else {
            self.ret.or(self.arrow)
        };
        if self.kind == MemberKind::Constructor {
            e.sig.ctor = Some(if self.feats.iter().any(|f| f == "factory") {
                Ctor::Factory
            } else {
                Ctor::Generative
            });
        }
    }
}

/// Fills a field or a constant: its type and initializer, and its const, static, final and late
/// badges.
pub(super) fn fill_field(
    e: &mut Entry<Sig>,
    kind: MemberKind,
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
    if kind == MemberKind::Constant {
        e.sig.flags.is_const = true;
        e.sig.flags.is_static = true;
    }
    e.sig.flags.is_final = feats.iter().any(|f| f == "final");
    e.sig.flags.is_late = feats.iter().any(|f| f == "late");
}
