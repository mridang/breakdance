//! Builds a signature from a parsed RBS method type, taking each parameter's name and default from
//! YARD where RBS leaves it out.

use super::context::Ctx;
use super::rbs_method::Parsed;
use super::yard_params::YardParam;
use crate::model::{Param, ParamKind, Signature, TypeParam, TypeRef};

/// Builds the signature of a parsed RBS method type, matching its positional parameters with the
/// YARD ones.
pub(crate) fn from_rbs(
    ctx: &Ctx,
    owner: &str,
    p: Parsed,
    mtv: &[String],
    ycls: &[YardParam],
    throws: Vec<TypeRef>,
) -> (Option<Signature>, Vec<TypeParam>) {
    let positional_names: Vec<&YardParam> = ycls
        .iter()
        .filter(|c| matches!(c.1, ParamKind::Positional | ParamKind::Variadic))
        .collect();
    let mut pos_idx = 0;
    let mut params = vec![];
    for (i, pp) in p.params.iter().enumerate() {
        let is_pos = matches!(pp.kind, ParamKind::Positional | ParamKind::Variadic);
        let ypos = if is_pos {
            pos_idx += 1;
            positional_names.get(pos_idx - 1).copied()
        } else {
            None
        };
        let name = pp
            .name
            .clone()
            .or_else(|| ypos.map(|c| c.0.clone()))
            .unwrap_or_else(|| format!("_{i}"));
        let default = ycls
            .iter()
            .find(|c| c.0 == name && c.1 == pp.kind)
            .and_then(|c| c.2.clone());
        params.push(Param {
            name,
            kind: pp.kind,
            ty: Some(ctx.ty_in(&pp.ty, owner, mtv)),
            optional: pp.optional,
            default,
        });
    }
    let yblock = ycls.iter().find(|c| c.1 == ParamKind::Block);
    if p.block.is_some() || yblock.is_some() {
        let (opt, ty) = match &p.block {
            Some((o, t)) => (*o, Some(ctx.ty_in(t, owner, mtv))),
            None => (true, None),
        };
        params.push(Param {
            name: yblock.map_or("block".to_string(), |b| b.0.clone()),
            kind: ParamKind::Block,
            ty,
            optional: opt,
            default: None,
        });
    }
    let returns = Some(ctx.ty_in(&p.ret, owner, mtv));
    (
        Some(Signature {
            params,
            returns,
            throws,
        }),
        p.tparams,
    )
}
