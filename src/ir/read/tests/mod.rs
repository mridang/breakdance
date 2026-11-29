use crate::model::{Deprecation, TypeRef};

mod counts;
mod fetch;
mod fixtures;
mod rich;
mod round_trip;

use super::*;
use crate::ir::load::load;
use crate::model::{Location, Origin, Param, ParamKind, Signature, Supertype, TypeParam};
use crate::store::db;
use sea_query::{Alias, Asterisk, Expr, Func, Query};
use serde_json::json;

const GO: &str = include_str!("../../../../tests/fixtures/go/snapshots/leakdemo-go.json");
const GO_HTML: &str = include_str!("../../../../tests/fixtures/go/snapshots/leakdemo-go-html.json");
const PYTHON: &str =
    include_str!("../../../../tests/fixtures/python/snapshots/leakdemo-python.json");

fn parse(text: &str) -> Snapshot {
    serde_json::from_str(text).unwrap()
}

/// Loads a snapshot into a fresh database and reads it back.
fn round_trip(snapshot: &Snapshot) -> Snapshot {
    let mut conn = Connection::open_in_memory().unwrap();
    let id = load(&mut conn, snapshot).unwrap();
    snapshot_of(&conn, id)
}

fn snapshot_of(conn: &Connection, id: i64) -> Snapshot {
    super::snapshot(conn, id).unwrap()
}

fn rows(conn: &Connection, table: &str) -> i64 {
    let mut q = Query::select();
    q.expr(Func::count(Expr::col(Asterisk)))
        .from(Alias::new(table));
    db::fetch_one(conn, &q, |row| row.get::<_, i64>(0))
        .unwrap()
        .unwrap()
}

/// Every type reference of a snapshot, nested arguments included.
fn type_refs(snap: &Snapshot) -> usize {
    fn one(t: &TypeRef) -> usize {
        1 + t.args.iter().map(one).sum::<usize>()
    }
    let mut n = 0;
    for s in &snap.symbols {
        n += s.ty.iter().map(one).sum::<usize>();
        n += s.supertypes.iter().map(|x| one(&x.ty)).sum::<usize>();
        for tp in &s.type_params {
            n += tp.bounds.iter().map(one).sum::<usize>();
            n += tp.default.iter().map(one).sum::<usize>();
        }
        if let Some(sig) = &s.signature {
            n += sig.returns.iter().map(one).sum::<usize>();
            n += sig.throws.iter().map(one).sum::<usize>();
            n += sig
                .params
                .iter()
                .filter_map(|p| p.ty.as_ref())
                .map(one)
                .sum::<usize>();
        }
    }
    n
}

fn named(text: &str) -> TypeRef {
    TypeRef::text(text)
}

fn index_of(snap: &Snapshot, id: &str) -> usize {
    snap.symbols
        .iter()
        .position(|s| s.id == id)
        .unwrap_or_else(|| panic!("no symbol {id}"))
}
