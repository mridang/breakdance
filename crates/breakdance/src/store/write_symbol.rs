use super::db;
use super::schema::SymbolWord;
use super::symbol_row::write_symbol_row;
use super::type_ctx::TypeCtx;
use super::write_types::{write_signature, write_type_params};
use crate::model::Symbol;
use anyhow::Result;
use rusqlite::Transaction;
use sea_query::Query;

pub(super) fn write_symbol(
    tx: &Transaction,
    rev: i64,
    pos: i64,
    s: &Symbol,
    next_ref: &mut i64,
) -> Result<()> {
    write_symbol_row(tx, rev, pos, s)?;
    write_words(tx, rev, pos, s)?;

    let mut ctx = TypeCtx {
        tx,
        rev,
        pos,
        owner: &s.id,
        next_ref,
    };
    if let Some(t) = &s.ty {
        ctx.write("ty", 0, 0, None, t)?;
    }

    write_type_params(tx, rev, pos, s, &mut ctx)?;

    for (slot, st) in s.supertypes.iter().enumerate() {
        ctx.write("supertype", slot, 0, Some(&st.relation), &st.ty)?;
    }

    write_signature(tx, rev, pos, s, &mut ctx)?;
    Ok(())
}

fn write_words(tx: &Transaction, rev: i64, pos: i64, s: &Symbol) -> Result<()> {
    for (kind, words) in [("modifier", &s.modifiers), ("annotation", &s.annotations)] {
        for (i, w) in words.iter().enumerate() {
            db::exec(
                tx,
                Query::insert()
                    .into_table(SymbolWord::Table)
                    .columns([
                        SymbolWord::RevisionId,
                        SymbolWord::SymbolPos,
                        SymbolWord::Owner,
                        SymbolWord::Kind,
                        SymbolWord::Position,
                        SymbolWord::Text,
                    ])
                    .values_panic([
                        rev.into(),
                        pos.into(),
                        s.id.clone().into(),
                        kind.into(),
                        (i as i64).into(),
                        w.clone().into(),
                    ]),
            )?;
        }
    }

    Ok(())
}
