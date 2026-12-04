//! Reads one snapshot of the IR into a `Side`. Each table is read with one bulk query, and its rows
//! are grouped by the symbol they belong to.

use super::member::Member;
use super::param::Param;
use super::side::Side;
use super::type_param::TypeParam;
use super::type_ref::TypeRef;
use crate::ir::schema::{
    IrAttribute, IrModifier, IrParam, IrRelation, IrSignature, IrSymbol, IrType, IrTypeParam,
    IrTypeParamBound, symbols_of,
};
use crate::store::db;
use anyhow::{Context, Result};
use rusqlite::{Connection, Row};
use sea_query::{Expr, ExprTrait, Iden, Query, SelectStatement};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

/// Reads the symbols of one snapshot, with the modifiers, parameters, relations, signatures and
/// type parameters the rules compare.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SnapshotLoader<'a> {
    /// The open database that holds the IR.
    conn: &'a Connection,
    /// The `ir_snapshot` id of the snapshot to read.
    snapshot: i64,
}

impl<'a> SnapshotLoader<'a> {
    /// A loader for one snapshot of the database.
    pub(crate) fn new(conn: &'a Connection, snapshot: i64) -> Self {
        Self { conn, snapshot }
    }

    /// Every symbol of the snapshot with all of its facts, keyed by qualified name.
    pub(crate) fn side(&self) -> Result<Side> {
        let types = self.types()?;
        let modifiers = self.modifiers()?;
        let params = self.params(&types)?;
        let signatures = self.signatures(&types)?;
        let relations = self.relations(&types)?;
        let setters = self.setters()?;
        let type_params = self.type_params(&types)?;
        let members: BTreeMap<String, Member> = symbols_of(self.conn, self.snapshot)?
            .iter()
            .map(|row| {
                let id = row.id;
                let member = Member {
                    qualified: row.qualified_name.clone(),
                    kind: row.kind,
                    kind_word: row
                        .kind
                        .map(|kind| kind.as_str().to_owned())
                        .unwrap_or_else(|| row.source_kind.clone()),
                    visibility: row.visibility,
                    internal: row.internal,
                    parent: row.parent_name.clone(),
                    file: row.file.clone(),
                    line: row.line,
                    modifiers: modifiers
                        .get(&id)
                        .map(|words| words.iter().cloned().collect())
                        .unwrap_or_default(),
                    ty: TypeRef::new(row.type_id.and_then(|t| types.get(&t).cloned())),
                    signature: signatures.get(&id).cloned(),
                    params: params.get(&id).cloned().unwrap_or_default(),
                    supertypes: relations
                        .get(&id)
                        .map(|pairs| pairs.iter().cloned().collect())
                        .unwrap_or_default(),
                    type_params: type_params.get(&id).cloned().unwrap_or_default(),
                    setter: setters.get(&id).cloned().flatten(),
                    value: row.value.clone(),
                };
                (member.qualified.clone(), member)
            })
            .collect();
        Ok(Side::new(members))
    }

    /// Every type id and its written text.
    fn types(&self) -> Result<HashMap<i64, String>> {
        let query = Self::types_table();
        Ok(self
            .rows(&query, |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })?
            .into_iter()
            .collect())
    }

    /// The modifier keywords of each symbol.
    fn modifiers(&self) -> Result<HashMap<i64, Vec<String>>> {
        let query = self.under_symbol(
            IrModifier::Table,
            IrModifier::SymbolId,
            &[IrModifier::SymbolId, IrModifier::SourceKeyword],
        );
        let rows = self.rows(&query, |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?;
        Ok(Self::grouped(
            rows.into_iter()
                .map(|(id, word)| (id, word.clone(), word))
                .collect(),
        ))
    }

    /// The parameters of each callable symbol, in position order.
    fn params(&self, types: &HashMap<i64, String>) -> Result<HashMap<i64, Vec<Param>>> {
        let query = self.under_symbol(
            IrParam::Table,
            IrParam::SymbolId,
            &[
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::Optional,
                IrParam::TypeId,
                IrParam::SourceKind,
                IrParam::DefaultText,
            ],
        );
        let rows = self.rows(&query, |r| {
            let param = Param {
                name: r.get(2)?,
                optional: r.get::<_, i64>(3)? != 0,
                ty: TypeRef::new(
                    r.get::<_, Option<i64>>(4)?
                        .and_then(|t| types.get(&t).cloned()),
                ),
                kind: r.get(5)?,
                default: r.get(6)?,
            };
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, param))
        })?;
        Ok(Self::grouped(rows))
    }

    /// The return type of each symbol that has a signature.
    fn signatures(&self, types: &HashMap<i64, String>) -> Result<HashMap<i64, TypeRef>> {
        let query = self.under_symbol(
            IrSignature::Table,
            IrSignature::SymbolId,
            &[IrSignature::SymbolId, IrSignature::ReturnsTypeId],
        );
        let rows = self.rows(&query, |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?))
        })?;
        Ok(rows
            .into_iter()
            .map(|(id, returns)| {
                let text = returns.and_then(|t| types.get(&t).cloned());
                (id, TypeRef::new(text))
            })
            .collect())
    }

    /// The supertype relations of each symbol, as (relation, type text) pairs.
    fn relations(
        &self,
        types: &HashMap<i64, String>,
    ) -> Result<HashMap<i64, Vec<(String, String)>>> {
        let query = self.under_symbol(
            IrRelation::Table,
            IrRelation::SymbolId,
            &[
                IrRelation::SymbolId,
                IrRelation::SourceRelation,
                IrRelation::TypeId,
            ],
        );
        let rows = self.rows(&query, |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        Ok(Self::grouped(
            rows.into_iter()
                .map(|(id, relation, ty)| {
                    let text = types.get(&ty).cloned().unwrap_or_default();
                    let pair = (relation, text);
                    (id, pair.clone(), pair)
                })
                .collect(),
        ))
    }

    /// The setter visibility of each property, from its `ext.setter` attribute. The adapter stores
    /// the accessor visibility as a JSON string, or null when the setter is absent.
    fn setters(&self) -> Result<HashMap<i64, Option<String>>> {
        let query = self
            .under_symbol(
                IrAttribute::Table,
                IrAttribute::SymbolId,
                &[IrAttribute::SymbolId, IrAttribute::Value],
            )
            .and_where(Expr::col((IrAttribute::Table, IrAttribute::Key)).eq("ext.setter"))
            .take();
        let rows = self.rows(&query, |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?;
        Ok(rows
            .into_iter()
            .map(|(id, value)| {
                let visibility = serde_json::from_str::<Value>(&value)
                    .ok()
                    .and_then(|json| json.as_str().map(str::to_owned));
                (id, visibility)
            })
            .collect())
    }

    /// The type parameters of each generic symbol, with the written text of their bounds.
    fn type_params(&self, types: &HashMap<i64, String>) -> Result<HashMap<i64, Vec<TypeParam>>> {
        let bound_rows = self.rows(&self.bounds_under(), |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        let bounds: HashMap<i64, Vec<String>> = Self::grouped(
            bound_rows
                .into_iter()
                .map(|(param, position, ty)| {
                    let text = types.get(&ty).cloned().unwrap_or_default();
                    (param, position, text)
                })
                .collect(),
        );
        let query = self.under_symbol(
            IrTypeParam::Table,
            IrTypeParam::SymbolId,
            &[
                IrTypeParam::SymbolId,
                IrTypeParam::Position,
                IrTypeParam::Id,
                IrTypeParam::Name,
            ],
        );
        let rows = self.rows(&query, |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                (r.get::<_, i64>(2)?, r.get::<_, String>(3)?),
            ))
        })?;
        Ok(Self::grouped(rows)
            .into_iter()
            .map(|(id, named)| {
                let params = named
                    .into_iter()
                    .map(|(param_id, name)| TypeParam {
                        bounds: bounds.get(&param_id).cloned().unwrap_or_default(),
                        name,
                    })
                    .collect();
                (id, params)
            })
            .collect())
    }

    /// Runs one query and maps its rows, with a context that names the .NET rules.
    fn rows<T>(
        &self,
        query: &SelectStatement,
        map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>> {
        db::fetch(self.conn, query, map).context("reading the IR for a .NET rule")
    }

    /// Groups `(owner, order, value)` rows by owner, each group in order. Equal rows are kept once.
    fn grouped<K, O, V>(items: Vec<(K, O, V)>) -> HashMap<K, Vec<V>>
    where
        K: Ord + Hash + Clone,
        O: Ord,
        V: Clone,
    {
        let entries: Vec<((K, O), V)> = items
            .into_iter()
            .map(|(owner, order, value)| ((owner, order), value))
            .collect::<BTreeMap<_, _>>()
            .into_iter()
            .collect();
        entries
            .chunk_by(|a, b| a.0.0 == b.0.0)
            .map(|group| {
                let owner = group[0].0.0.clone();
                (
                    owner,
                    group.iter().map(|(_, value)| value.clone()).collect(),
                )
            })
            .collect()
    }

    /// Rows of one table for this snapshot, each joined to its symbol. `columns` belong to `table`.
    fn under_symbol<T: Iden + Copy + 'static>(
        &self,
        table: T,
        symbol_col: T,
        columns: &[T],
    ) -> SelectStatement {
        Query::select()
            .columns(columns.iter().map(|col| (table, *col)))
            .from(table)
            .inner_join(
                IrSymbol::Table,
                Expr::col((table, symbol_col)).equals((IrSymbol::Table, IrSymbol::Id)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(self.snapshot))
            .take()
    }

    /// The bounds of the type parameters of this snapshot: type parameter id, position, bound type
    /// id.
    fn bounds_under(&self) -> SelectStatement {
        Query::select()
            .columns([
                (IrTypeParamBound::Table, IrTypeParamBound::TypeParamId),
                (IrTypeParamBound::Table, IrTypeParamBound::Position),
                (IrTypeParamBound::Table, IrTypeParamBound::TypeId),
            ])
            .from(IrTypeParamBound::Table)
            .inner_join(
                IrTypeParam::Table,
                Expr::col((IrTypeParamBound::Table, IrTypeParamBound::TypeParamId))
                    .equals((IrTypeParam::Table, IrTypeParam::Id)),
            )
            .inner_join(
                IrSymbol::Table,
                Expr::col((IrTypeParam::Table, IrTypeParam::SymbolId))
                    .equals((IrSymbol::Table, IrSymbol::Id)),
            )
            .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(self.snapshot))
            .take()
    }

    /// The select statement of every type id and its written text.
    fn types_table() -> SelectStatement {
        Query::select()
            .columns([IrType::Id, IrType::Text])
            .from(IrType::Table)
            .take()
    }
}
