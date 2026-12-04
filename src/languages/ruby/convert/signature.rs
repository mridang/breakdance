//! Builds a method's signature from its YARD parameter and return tags.

use super::context::Ctx;
use super::signature_yard::from_yard;
use super::yard::yard_types;
use super::yard_params::classify;
use crate::base::html::Entry;
use crate::languages::ruby::dump::{RbSig, Tag};
use crate::model::{Signature, TypeRef};

/// Builds the signature of the method `yard` documents, under the type `owner`. A method with no
/// YARD entry has no signature.
pub(crate) fn build_signature(
    ctx: &Ctx,
    owner: &str,
    yard: Option<&Entry<RbSig>>,
    ctor: bool,
) -> Option<Signature> {
    let y = yard?;
    let ytags: &[Tag] = &y.sig.tags;
    let throws: Vec<TypeRef> = ytags
        .iter()
        .filter(|t| t.tag.as_deref() == Some("raise"))
        .flat_map(|t| t.types.clone().unwrap_or_default())
        .map(|t| ctx.ty(&yard_types(&[t]), owner))
        .collect();
    from_yard(ctx, owner, &classify(&y.sig.params), ytags, throws, ctor)
}
