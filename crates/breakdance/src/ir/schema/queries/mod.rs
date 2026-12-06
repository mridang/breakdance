use crate::ir::schema::idents::IrSymbol;
use sea_query::{Expr, ExprTrait, IntoColumnRef, Query, SimpleExpr};

mod members;
mod signature;
mod snapshot;
mod type_params;
mod types;

pub use members::*;
pub use signature::*;
pub use snapshot::*;
pub use type_params::*;
pub use types::*;

/// Which symbols a child-table query covers: one symbol by its id, or every symbol of a snapshot.
/// The reader of a whole snapshot reads each child table once with `Snapshot`, where a per-symbol
/// lookup would run one query per symbol.
#[derive(Clone, Copy, Debug)]
pub enum Scope {
    /// The symbol with this id.
    Symbol(i64),
    /// Every symbol of the snapshot with this id.
    Snapshot(i64),
}

impl Scope {
    /// The condition that keeps the rows whose `column` names a symbol in scope. The snapshot form
    /// reads the symbol ids of the snapshot through `ir_symbol`'s snapshot index.
    pub(crate) fn on(self, column: impl IntoColumnRef) -> SimpleExpr {
        match self {
            Scope::Symbol(id) => Expr::col(column).eq(id),
            Scope::Snapshot(snapshot_id) => Expr::col(column).in_subquery(
                Query::select()
                    .column(IrSymbol::Id)
                    .from(IrSymbol::Table)
                    .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
                    .take(),
            ),
        }
    }
}
