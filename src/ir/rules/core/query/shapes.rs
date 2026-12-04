//! Queries for the shape of each symbol of one snapshot: modifiers, supertypes, type parameters
//! with their bounds, and attributes.

use crate::ir::rules::core::shape::Shape;
use crate::ir::rules::core::type_param::TypeParam;
use crate::ir::schema::{
    IrAttribute, IrModifier, IrRelation, IrSymbol, IrType, IrTypeParam, IrTypeParamBound,
};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Alias, Expr, ExprTrait, Iden, Order, Query, SelectStatement};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The shape queries for one snapshot. Each reads one table joined to the snapshot's symbols.
pub struct ShapeQuery {
    snapshot: i64,
}

impl ShapeQuery {
    /// Creates the queries for the given snapshot.
    pub fn new(snapshot: i64) -> Self {
        Self { snapshot }
    }

    /// Reads the shape of every symbol that has one, keyed by symbol id.
    pub(crate) fn by_symbol(&self, conn: &Connection) -> Result<HashMap<i64, Shape>> {
        let modifiers: BTreeMap<i64, BTreeSet<String>> =
            Self::grouped(db::fetch(conn, &self.modifiers(), |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?);
        let relations: Vec<(i64, (String, String, Option<String>))> =
            db::fetch(conn, &self.relations(), |r| {
                let text: Option<String> = r.get(2)?;
                Ok((r.get(0)?, (r.get(1)?, text.unwrap_or_default(), r.get(3)?)))
            })?;
        let supertypes: BTreeMap<i64, BTreeSet<(String, String)>> = Self::grouped(
            relations
                .iter()
                .map(|(id, (relation, text, _))| (*id, (relation.clone(), text.clone())))
                .collect(),
        );
        let supertype_names: BTreeMap<i64, BTreeSet<String>> = Self::grouped(
            relations
                .into_iter()
                .map(|(id, (_, text, target))| (id, target.unwrap_or(text)))
                .collect(),
        );
        let type_params = self.type_params(conn)?;
        let attributes: BTreeMap<i64, BTreeMap<String, String>> =
            Self::grouped(db::fetch(conn, &self.attributes(), |r| {
                Ok((r.get(0)?, (r.get(1)?, r.get(2)?)))
            })?);
        let ids: BTreeSet<i64> = modifiers
            .keys()
            .chain(supertypes.keys())
            .chain(type_params.keys())
            .chain(attributes.keys())
            .copied()
            .collect();
        Ok(ids
            .into_iter()
            .map(|id| {
                let shape = Shape::new(
                    modifiers.get(&id).cloned().unwrap_or_default(),
                    supertypes.get(&id).cloned().unwrap_or_default(),
                    type_params.get(&id).cloned().unwrap_or_default(),
                    attributes.get(&id).cloned().unwrap_or_default(),
                )
                .with_supertype_names(supertype_names.get(&id).cloned().unwrap_or_default());
                (id, shape)
            })
            .collect())
    }

    /// Reads the type parameters of each symbol in position order, each with its bounds.
    fn type_params(&self, conn: &Connection) -> Result<BTreeMap<i64, Vec<TypeParam>>> {
        let bounds: BTreeMap<i64, Vec<String>> =
            Self::grouped(db::fetch(conn, &self.bounds(), |r| {
                let text: Option<String> = r.get(1)?;
                Ok((r.get(0)?, text.unwrap_or_default()))
            })?);
        let rows = db::fetch(conn, &self.type_param_rows(), |r| {
            let (symbol, id, name): (i64, i64, String) = (r.get(0)?, r.get(1)?, r.get(2)?);
            let bounds = bounds.get(&id).cloned().unwrap_or_default();
            Ok((symbol, TypeParam::new(name, bounds)))
        })?;
        Ok(Self::grouped(rows))
    }

    /// Groups rows that arrive ordered by their owner into one collection per owner.
    fn grouped<V: Clone, C: FromIterator<V>>(rows: Vec<(i64, V)>) -> BTreeMap<i64, C> {
        rows.chunk_by(|a, b| a.0 == b.0)
            .map(|group| (group[0].0, group.iter().map(|(_, v)| v.clone()).collect()))
            .collect()
    }

    /// Every statement the shape is read with, for checking their query plans.
    pub fn statements(&self) -> [SelectStatement; 5] {
        [
            self.modifiers(),
            self.relations(),
            self.type_param_rows(),
            self.bounds(),
            self.attributes(),
        ]
    }

    /// The modifier keywords of the snapshot's symbols: symbol id, keyword.
    fn modifiers(&self) -> SelectStatement {
        self.under_symbol(IrModifier::Table, IrModifier::SymbolId)
            .column((IrModifier::Table, IrModifier::SourceKeyword))
            .order_by((IrModifier::Table, IrModifier::SymbolId), Order::Asc)
            .take()
    }

    /// The supertypes of the snapshot's symbols: symbol id, relation, written type, resolved
    /// target.
    fn relations(&self) -> SelectStatement {
        self.under_symbol(IrRelation::Table, IrRelation::SymbolId)
            .column((IrRelation::Table, IrRelation::SourceRelation))
            .expr_as(
                Expr::col((IrType::Table, IrType::Text)),
                Alias::new("type_text"),
            )
            .column((IrType::Table, IrType::TargetName))
            .left_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id))
                    .equals((IrRelation::Table, IrRelation::TypeId)),
            )
            .order_by((IrRelation::Table, IrRelation::SymbolId), Order::Asc)
            .take()
    }

    /// The type parameters of the snapshot's symbols in position order: symbol id, id, name.
    fn type_param_rows(&self) -> SelectStatement {
        self.under_symbol(IrTypeParam::Table, IrTypeParam::SymbolId)
            .column((IrTypeParam::Table, IrTypeParam::Id))
            .column((IrTypeParam::Table, IrTypeParam::Name))
            .order_by((IrTypeParam::Table, IrTypeParam::SymbolId), Order::Asc)
            .order_by((IrTypeParam::Table, IrTypeParam::Position), Order::Asc)
            .take()
    }

    /// The bounds of the snapshot's type parameters in position order: type parameter id, written
    /// type.
    fn bounds(&self) -> SelectStatement {
        Query::select()
            .column((IrTypeParamBound::Table, IrTypeParamBound::TypeParamId))
            .expr_as(
                Expr::col((IrType::Table, IrType::Text)),
                Alias::new("type_text"),
            )
            .from(IrTypeParamBound::Table)
            .inner_join(
                IrTypeParam::Table,
                Expr::col((IrTypeParam::Table, IrTypeParam::Id))
                    .equals((IrTypeParamBound::Table, IrTypeParamBound::TypeParamId)),
            )
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id))
                    .equals((IrTypeParam::Table, IrTypeParam::SymbolId)),
            )
            .left_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id))
                    .equals((IrTypeParamBound::Table, IrTypeParamBound::TypeId)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(self.snapshot))
            .order_by(
                (IrTypeParamBound::Table, IrTypeParamBound::TypeParamId),
                Order::Asc,
            )
            .order_by(
                (IrTypeParamBound::Table, IrTypeParamBound::Position),
                Order::Asc,
            )
            .take()
    }

    /// The attributes of the snapshot's symbols in insertion order: symbol id, key, value.
    fn attributes(&self) -> SelectStatement {
        self.under_symbol(IrAttribute::Table, IrAttribute::SymbolId)
            .column((IrAttribute::Table, IrAttribute::Key))
            .column((IrAttribute::Table, IrAttribute::Value))
            .order_by((IrAttribute::Table, IrAttribute::SymbolId), Order::Asc)
            .order_by((IrAttribute::Table, IrAttribute::Id), Order::Asc)
            .take()
    }

    /// Selects the symbol id of each row of `table` that belongs to a symbol of the snapshot.
    fn under_symbol<T: Iden + Copy + 'static>(&self, table: T, symbol: T) -> SelectStatement {
        Query::select()
            .column((table, symbol))
            .from(table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id)).equals((table, symbol)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(self.snapshot))
            .take()
    }
}

#[cfg(test)]
#[path = "shapes.test.rs"]
mod tests;
