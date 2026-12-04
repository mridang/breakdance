//! Builds a method's signature from its RBS overloads and YARD tags, preferring RBS whenever it
//! parses.

use super::context::Ctx;
use super::rbs_method::{Parsed, parse_method_type};
use super::signature_rbs::from_rbs;
use super::signature_yard::from_yard;
use super::yard::yard_types;
use super::yard_params::classify;
use crate::base::html::Entry;
use crate::model::{Signature, TypeParam, TypeRef, Unresolved};
use crate::ruby::dump::{RMember, RbSig, Tag};

/// Builds the signature and the method's own type parameters for `id`; YARD tags are the fallback
/// to RBS.
pub(crate) fn build_signature(
    ctx: &Ctx,
    owner: &str,
    id: &str,
    yard: Option<&Entry<RbSig>>,
    rbs: &[&RMember],
    ctor: bool,
    un: &mut Vec<Unresolved>,
) -> (Option<Signature>, Vec<TypeParam>) {
    let overloads: Vec<&String> = rbs.iter().flat_map(|m| m.overloads.iter()).collect();
    let mut parsed: Option<Parsed> = None;
    if let Some(first) = overloads.first() {
        parsed = parse_method_type(first, ctx, owner);
        if parsed.is_none() {
            un.push(Unresolved {
                symbol: Some(id.into()),
                reason: format!("unparsable RBS method type: {first}"),
            });
        }
    }
    let mtv: Vec<String> = parsed
        .as_ref()
        .map(|p| p.tparams.iter().map(|t| t.name.clone()).collect())
        .unwrap_or_default();
    let yp = yard.map(|y| y.sig.params.as_slice()).unwrap_or(&[]);
    let ytags: &[Tag] = yard.map(|y| y.sig.tags.as_slice()).unwrap_or(&[]);
    let ycls = classify(yp);
    let throws: Vec<TypeRef> = ytags
        .iter()
        .filter(|t| t.tag.as_deref() == Some("raise"))
        .flat_map(|t| t.types.clone().unwrap_or_default())
        .map(|t| ctx.ty(&yard_types(&[t]), owner))
        .collect();
    if let Some(p) = parsed {
        return from_rbs(ctx, owner, p, &mtv, &ycls, throws);
    }
    if yard.is_none() {
        return (None, vec![]);
    }
    (from_yard(ctx, owner, &ycls, ytags, throws, ctor), vec![])
}
