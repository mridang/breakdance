//! Public-API and hidden symbol sets: a visible symbol is public API unless the policy is in
//! explicit mode and it carries no marker.

use super::super::columns::{col, exists_in};
use super::super::names::{ApiSym, BasePublic, Config, HiddenSym, Symbol};
use crate::store::db;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, JoinType, Query};

pub(super) fn api_and_hidden(conn: &Connection) -> rusqlite::Result<()> {
    db::exec(
        conn,
        Query::insert()
            .into_table(ApiSym::Table)
            .columns([ApiSym::Id])
            .select_from(
                Query::select()
                    .column((Symbol::Table, Symbol::Id))
                    .from(Symbol::Table)
                    .join(
                        JoinType::InnerJoin,
                        BasePublic::Table,
                        col(BasePublic::Table, BasePublic::Id).equals((Symbol::Table, Symbol::Id)),
                    )
                    .and_where(
                        Expr::SubQuery(
                            None,
                            Box::new(
                                Query::select()
                                    .column(Config::Explicit)
                                    .from(Config::Table)
                                    .to_owned()
                                    .into(),
                            ),
                        )
                        .eq(0)
                        .or(col(Symbol::Table, Symbol::Marked).eq(1)),
                    )
                    .to_owned(),
            )
            .expect("columns match"),
    )?;

    db::exec(
        conn,
        Query::insert()
            .into_table(HiddenSym::Table)
            .columns([HiddenSym::Id])
            .select_from(
                Query::select()
                    .column((Symbol::Table, Symbol::Id))
                    .from(Symbol::Table)
                    .and_where(
                        Expr::exists(exists_in(
                            ApiSym::Table,
                            ApiSym::Id,
                            col(Symbol::Table, Symbol::Id),
                        ))
                        .not(),
                    )
                    .to_owned(),
            )
            .expect("columns match"),
    )?;
    Ok(())
}
