use super::*;
use crate::store::db;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Query};

mod flags;
mod idempotent;
mod kinds;

fn fresh() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    create(&conn).unwrap();
    conn
}
