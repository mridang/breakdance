//! Builds a signature from YARD's parameter and return tags, for a method that RBS does not
//! describe.

use super::context::Ctx;
use super::yard::yard_type_of;
use super::yard_params::YardParam;
use crate::languages::ruby::dump::Tag;
use crate::model::{Param, ParamKind, Signature, TypeRef};

/// Builds the signature from YARD: parameter types from `@param`, the return type from `@return`
/// (none for a constructor).
pub(crate) fn from_yard(
    ctx: &Ctx,
    owner: &str,
    ycls: &[YardParam],
    ytags: &[Tag],
    throws: Vec<TypeRef>,
    ctor: bool,
) -> Option<Signature> {
    let params: Vec<Param> = ycls
        .iter()
        .map(|(n, k, d)| {
            let ty = if *k == ParamKind::Block {
                None
            } else {
                yard_type_of(ytags, "param", Some(n)).map(|t| ctx.ty(&t, owner))
            };
            Param {
                name: n.clone(),
                kind: *k,
                ty,
                optional: d.is_some()
                    || matches!(
                        k,
                        ParamKind::Variadic | ParamKind::KeywordVariadic | ParamKind::Block
                    ),
                default: d.clone(),
            }
        })
        .collect();
    let returns = if ctor {
        None
    } else {
        yard_type_of(ytags, "return", None).map(|t| ctx.ty(&t, owner))
    };
    Some(Signature {
        params,
        returns,
        throws,
    })
}
