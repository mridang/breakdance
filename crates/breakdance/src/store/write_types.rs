use super::db;
use super::schema;
use super::text::to_text;
use super::type_ctx::TypeCtx;
use crate::model::Symbol;
use anyhow::Result;
use rusqlite::Transaction;
use sea_query::Query;

pub(super) fn write_type_params(
    tx: &Transaction,
    rev: i64,
    pos: i64,
    s: &Symbol,
    ctx: &mut TypeCtx<'_>,
) -> Result<()> {
    for (slot, tp) in s.type_params.iter().enumerate() {
        db::exec(
            tx,
            Query::insert()
                .into_table(schema::TypeParam::Table)
                .columns([
                    schema::TypeParam::RevisionId,
                    schema::TypeParam::SymbolPos,
                    schema::TypeParam::Owner,
                    schema::TypeParam::Position,
                    schema::TypeParam::Name,
                    schema::TypeParam::Variance,
                ])
                .values_panic([
                    rev.into(),
                    pos.into(),
                    s.id.clone().into(),
                    (slot as i64).into(),
                    tp.name.clone().into(),
                    tp.variance.clone().into(),
                ]),
        )?;
        for (i, b) in tp.bounds.iter().enumerate() {
            ctx.write("bound", slot, i, None, b)?;
        }
        if let Some(d) = &tp.default {
            ctx.write("default", slot, 0, None, d)?;
        }
    }

    Ok(())
}

pub(super) fn write_signature(
    tx: &Transaction,
    rev: i64,
    pos: i64,
    s: &Symbol,
    ctx: &mut TypeCtx<'_>,
) -> Result<()> {
    if let Some(sig) = &s.signature {
        for (slot, p) in sig.params.iter().enumerate() {
            db::exec(
                tx,
                Query::insert()
                    .into_table(schema::Param::Table)
                    .columns([
                        schema::Param::RevisionId,
                        schema::Param::SymbolPos,
                        schema::Param::Owner,
                        schema::Param::Position,
                        schema::Param::Name,
                        schema::Param::Kind,
                        schema::Param::Optional,
                        schema::Param::DefaultValue,
                    ])
                    .values_panic([
                        rev.into(),
                        pos.into(),
                        s.id.clone().into(),
                        (slot as i64).into(),
                        p.name.clone().into(),
                        to_text(&p.kind)?.into(),
                        p.optional.into(),
                        p.default.clone().into(),
                    ]),
            )?;
            if let Some(t) = &p.ty {
                ctx.write("param", slot, 0, None, t)?;
            }
        }
        if let Some(r) = &sig.returns {
            ctx.write("return", 0, 0, None, r)?;
        }
        for (i, t) in sig.throws.iter().enumerate() {
            ctx.write("throw", 0, i, None, t)?;
        }
    }

    Ok(())
}
