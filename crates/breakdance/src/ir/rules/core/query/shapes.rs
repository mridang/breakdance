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
            Self::grouped(ModifierQuery::rows(conn, self.snapshot)?);
        let relations = RelationQuery::rows(conn, self.snapshot)?;
        let relations_of: BTreeMap<i64, Vec<(String, String)>> = Self::grouped(
            relations
                .iter()
                .map(|(id, (relation, text, _))| (*id, (relation.clone(), text.clone())))
                .collect(),
        );
        let named: Vec<(i64, (String, String))> = relations
            .into_iter()
            .map(|(id, (relation, text, target))| (id, (relation, target.unwrap_or(text))))
            .collect();
        let names: Vec<(i64, String)> = named.iter().map(|(id, (_, n))| (*id, n.clone())).collect();
        let supertype_relations: BTreeMap<i64, Vec<(String, String)>> = Self::grouped(named);
        let supertype_names: BTreeMap<i64, BTreeSet<String>> = Self::grouped(names.clone());
        let supertypes_in_order: BTreeMap<i64, Vec<String>> = Self::grouped(names);
        let type_params = self.type_params(conn)?;
        let attributes: BTreeMap<i64, BTreeMap<String, String>> =
            Self::grouped(AttributeQuery::rows(conn, self.snapshot)?);
        let ids: BTreeSet<i64> = modifiers
            .keys()
            .chain(relations_of.keys())
            .chain(type_params.keys())
            .chain(attributes.keys())
            .copied()
            .collect();
        Ok(ids
            .into_iter()
            .map(|id| {
                let shape = Shape::new(
                    modifiers.get(&id).cloned().unwrap_or_default(),
                    relations_of.get(&id).cloned().unwrap_or_default(),
                    type_params.get(&id).cloned().unwrap_or_default(),
                    attributes.get(&id).cloned().unwrap_or_default(),
                )
                .with_supertype_names(supertype_names.get(&id).cloned().unwrap_or_default())
                .with_supertypes_in_order(supertypes_in_order.get(&id).cloned().unwrap_or_default())
                .with_supertype_relations(
                    supertype_relations.get(&id).cloned().unwrap_or_default(),
                );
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
            let default: Option<String> = r.get(3)?;
            let bounds = bounds.get(&id).cloned().unwrap_or_default();
            Ok((symbol, TypeParam::new(name, bounds).with_default(default)))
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
            ModifierQuery::for_snapshot(self.snapshot),
            RelationQuery::for_snapshot(self.snapshot),
            self.type_param_rows(),
            self.bounds(),
            AttributeQuery::for_snapshot(self.snapshot),
        ]
    }

    /// The type parameters of the snapshot's symbols in position order: symbol id, id, name and
    /// the written text of the default, when it has one.
    fn type_param_rows(&self) -> SelectStatement {
        Self::under_symbol(self.snapshot, IrTypeParam::Table, IrTypeParam::SymbolId)
            .column((IrTypeParam::Table, IrTypeParam::Id))
            .column((IrTypeParam::Table, IrTypeParam::Name))
            .expr_as(
                Expr::col((IrType::Table, IrType::Text)),
                Alias::new("default_text"),
            )
            .left_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id))
                    .equals((IrTypeParam::Table, IrTypeParam::DefaultTypeId)),
            )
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

    /// Selects the symbol id of each row of `table` that belongs to a symbol of the snapshot.
    fn under_symbol<T: Iden + Copy + 'static>(
        snapshot: i64,
        table: T,
        symbol: T,
    ) -> SelectStatement {
        Query::select()
            .column((table, symbol))
            .from(table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrSymbol::Table, IrSymbol::Id)).equals((table, symbol)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
            .take()
    }
}

/// The modifier keywords of one snapshot's symbols.
pub struct ModifierQuery;

impl ModifierQuery {
    /// Reads every modifier keyword of the snapshot as `(symbol id, keyword)`, by symbol.
    pub(crate) fn rows(conn: &Connection, snapshot: i64) -> Result<Vec<(i64, String)>> {
        Ok(db::fetch(conn, &Self::for_snapshot(snapshot), |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?)
    }

    /// Selects symbol id and keyword of every modifier of the snapshot's symbols.
    pub fn for_snapshot(snapshot: i64) -> SelectStatement {
        ShapeQuery::under_symbol(snapshot, IrModifier::Table, IrModifier::SymbolId)
            .column((IrModifier::Table, IrModifier::SourceKeyword))
            .order_by((IrModifier::Table, IrModifier::SymbolId), Order::Asc)
            .take()
    }
}

/// The supertype and implementation relations of one snapshot's symbols.
pub struct RelationQuery;

/// One relation row: the symbol id, then its relation, written type and resolved target.
pub(crate) type RelationRow = (i64, (String, String, Option<String>));

impl RelationQuery {
    /// Reads every relation of the snapshot as `(symbol id, (relation, written type, resolved
    /// target))`, by symbol and in position order. A relation with no written type has an empty
    /// one.
    pub(crate) fn rows(conn: &Connection, snapshot: i64) -> Result<Vec<RelationRow>> {
        Ok(db::fetch(conn, &Self::for_snapshot(snapshot), |r| {
            let text: Option<String> = r.get(2)?;
            Ok((r.get(0)?, (r.get(1)?, text.unwrap_or_default(), r.get(3)?)))
        })?)
    }

    /// Selects symbol id, relation, written type and resolved target of every relation of the
    /// snapshot's symbols, in position order.
    pub fn for_snapshot(snapshot: i64) -> SelectStatement {
        ShapeQuery::under_symbol(snapshot, IrRelation::Table, IrRelation::SymbolId)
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
            .order_by((IrRelation::Table, IrRelation::Position), Order::Asc)
            .take()
    }
}

/// The attribute values of one snapshot's symbols.
pub struct AttributeQuery;

impl AttributeQuery {
    /// Reads every attribute of the snapshot as `(symbol id, (key, value))`, by symbol and in
    /// insertion order.
    pub(crate) fn rows(conn: &Connection, snapshot: i64) -> Result<Vec<(i64, (String, String))>> {
        Ok(db::fetch(conn, &Self::for_snapshot(snapshot), |r| {
            Ok((r.get(0)?, (r.get(1)?, r.get(2)?)))
        })?)
    }

    /// Selects symbol id, key and value of every attribute of the snapshot's symbols.
    pub fn for_snapshot(snapshot: i64) -> SelectStatement {
        ShapeQuery::under_symbol(snapshot, IrAttribute::Table, IrAttribute::SymbolId)
            .column((IrAttribute::Table, IrAttribute::Key))
            .column((IrAttribute::Table, IrAttribute::Value))
            .order_by((IrAttribute::Table, IrAttribute::SymbolId), Order::Asc)
            .order_by((IrAttribute::Table, IrAttribute::Id), Order::Asc)
            .take()
    }
}

#[cfg(test)]
#[path = "shapes.test.rs"]
mod tests;
