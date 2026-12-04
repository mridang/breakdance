//! One snapshot's Dart facts, keyed by qualified name, and the queries that load them.

use super::param::Param;
use super::scope::{Grouped, SnapshotScope, TypeTexts};
use super::sym::Sym;
use super::type_change::TypeText;
use crate::ir::schema::{IrModifier, IrParam, IrRelation, IrSignature, SymbolRow, symbols_of};
use crate::ir::vocab::{SymbolKind, Visibility};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// One snapshot's Dart facts, keyed by qualified name.
pub struct Side {
    pub syms: BTreeMap<String, Sym>,
    /// Public symbols whose ancestors are all public.
    pub pubsym: BTreeSet<String>,
    pub params: BTreeMap<String, Vec<Param>>,
    /// Written return type of callables that have one.
    pub returns: BTreeMap<String, String>,
    /// Written type of non-callable symbols (fields, properties, constants) and their value.
    pub attrs: BTreeMap<String, String>,
    /// Written value of symbols that carry one (constants).
    pub values: BTreeMap<String, String>,
    /// Written supertypes in declaration order.
    pub supers: BTreeMap<String, Vec<String>>,
    /// Raw modifier words as the snapshot spells them (`static`, `final`, `const`, `set`, ...).
    pub mods: BTreeMap<String, BTreeSet<String>>,
}

impl Side {
    /// Reads one snapshot's symbols, callables, parameters, attributes, supertypes and modifiers.
    pub fn load(conn: &Connection, snapshot: i64, types: &TypeTexts) -> Result<Self> {
        let scope = SnapshotScope(snapshot);
        let rows = symbols_of(conn, snapshot)?;
        let qname: HashMap<i64, String> = rows
            .iter()
            .map(|r| (r.id, r.qualified_name.clone()))
            .collect();
        let (returns, callables) = Side::signatures(conn, &scope, types, &qname)?;
        Ok(Side {
            syms: rows
                .iter()
                .map(|r| (r.qualified_name.clone(), Side::sym_of(r, &qname)))
                .collect(),
            pubsym: Side::public_names(&rows),
            params: Side::param_map(conn, &scope, types, &qname)?,
            returns,
            attrs: Side::attr_map(&rows, &callables, types),
            values: rows
                .iter()
                .filter_map(|r| Some((r.qualified_name.clone(), r.value.clone()?)))
                .collect(),
            supers: Side::super_map(conn, &scope, types, &qname)?,
            mods: Side::mod_map(conn, &scope, &qname)?,
        })
    }

    /// The symbol as the rules read it, with its parent named by qualified name.
    fn sym_of(r: &SymbolRow, qname: &HashMap<i64, String>) -> Sym {
        Sym {
            kind: r.kind,
            kind_word: r
                .kind
                .map(|k| k.as_str().to_string())
                .unwrap_or_else(|| r.source_kind.clone()),
            name: r.name.clone(),
            visibility: r.visibility,
            internal: r.internal,
            parent: r.parent_id.and_then(|p| qname.get(&p).cloned()),
            file: r.file.clone(),
            line: r.line,
        }
    }

    /// The qualified names of the public symbols whose ancestors are all public.
    fn public_names(rows: &[SymbolRow]) -> BTreeSet<String> {
        let ids = Side::public_ids(rows, HashSet::new());
        rows.iter()
            .filter(|r| ids.contains(&r.id))
            .map(|r| r.qualified_name.clone())
            .collect()
    }

    /// The fixpoint of the public set: a public symbol joins when its parent is already public.
    fn public_ids(rows: &[SymbolRow], known: HashSet<i64>) -> HashSet<i64> {
        let next: HashSet<i64> = rows
            .iter()
            .filter(|r| {
                r.visibility == Some(Visibility::Public)
                    && r.parent_id.map_or(true, |p| known.contains(&p))
            })
            .map(|r| r.id)
            .collect();
        if next.len() == known.len() {
            next
        } else {
            Side::public_ids(rows, next)
        }
    }

    /// Reads the written return type of every callable, and returns the ids of the callables.
    fn signatures(
        conn: &Connection,
        scope: &SnapshotScope,
        types: &TypeTexts,
        qname: &HashMap<i64, String>,
    ) -> Result<(BTreeMap<String, String>, HashSet<i64>)> {
        let q = Query::select()
            .columns([IrSignature::SymbolId, IrSignature::ReturnsTypeId])
            .from(IrSignature::Table)
            .and_where(Expr::col(IrSignature::SymbolId).in_subquery(scope.symbol_ids()))
            .to_owned();
        let rows = db::fetch(conn, &q, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, Option<i64>>("returns_type_id")?,
            ))
        })?;
        let callables = rows.iter().map(|(id, _)| *id).collect();
        let returns = rows
            .iter()
            .filter_map(|(id, returns)| {
                let name = qname.get(id)?;
                let text = types.text((*returns)?)?;
                Some((name.clone(), text.clone()))
            })
            .collect();
        Ok((returns, callables))
    }

    /// The written type or value of every non-callable symbol that carries one.
    fn attr_map(
        rows: &[SymbolRow],
        callables: &HashSet<i64>,
        types: &TypeTexts,
    ) -> BTreeMap<String, String> {
        rows.iter()
            .filter(|r| !callables.contains(&r.id) && (r.type_id.is_some() || r.value.is_some()))
            .map(|r| {
                let ty = r
                    .type_id
                    .and_then(|t| types.text(t).cloned())
                    .unwrap_or_default();
                (r.qualified_name.clone(), ty)
            })
            .collect()
    }

    /// The parameters of every callable, in position order, with their written types and defaults.
    fn param_map(
        conn: &Connection,
        scope: &SnapshotScope,
        types: &TypeTexts,
        qname: &HashMap<i64, String>,
    ) -> Result<BTreeMap<String, Vec<Param>>> {
        let q = Query::select()
            .columns([
                IrParam::SymbolId,
                IrParam::Position,
                IrParam::Name,
                IrParam::SourceKind,
                IrParam::TypeId,
                IrParam::Optional,
                IrParam::DefaultText,
            ])
            .from(IrParam::Table)
            .and_where(Expr::col(IrParam::SymbolId).in_subquery(scope.symbol_ids()))
            .order_by(IrParam::SymbolId, Order::Asc)
            .order_by(IrParam::Position, Order::Asc)
            .to_owned();
        let rows = db::fetch(conn, &q, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                Param {
                    pos: row.get("position")?,
                    name: row.get("name")?,
                    kind: row.get("source_kind")?,
                    ty: row
                        .get::<_, Option<i64>>("type_id")?
                        .and_then(|t| types.text(t).cloned())
                        .unwrap_or_default(),
                    optional: row.get("optional")?,
                    default: row
                        .get::<_, Option<String>>("default_text")?
                        .unwrap_or_default(),
                },
            ))
        })?;
        Ok(rows
            .chunk_by(|a, b| a.0 == b.0)
            .filter_map(|group| {
                let name = qname.get(&group[0].0)?;
                let params = group.iter().map(|(_, p)| p.clone()).collect();
                Some((name.clone(), params))
            })
            .collect())
    }

    /// The written supertypes of each symbol, in declaration order.
    fn super_map(
        conn: &Connection,
        scope: &SnapshotScope,
        types: &TypeTexts,
        qname: &HashMap<i64, String>,
    ) -> Result<BTreeMap<String, Vec<String>>> {
        let q = Query::select()
            .columns([
                IrRelation::SymbolId,
                IrRelation::Position,
                IrRelation::TypeId,
            ])
            .from(IrRelation::Table)
            .and_where(Expr::col(IrRelation::SymbolId).in_subquery(scope.symbol_ids()))
            .order_by(IrRelation::SymbolId, Order::Asc)
            .order_by(IrRelation::Position, Order::Asc)
            .to_owned();
        let rows = db::fetch(conn, &q, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, i64>("type_id")?,
            ))
        })?;
        Ok(rows
            .chunk_by(|a, b| a.0 == b.0)
            .filter_map(|group| {
                let name = qname.get(&group[0].0)?;
                let texts: Vec<String> = group
                    .iter()
                    .filter_map(|(_, t)| types.text(*t).cloned())
                    .collect();
                (!texts.is_empty()).then(|| (name.clone(), texts))
            })
            .collect())
    }

    /// The raw modifier words of each symbol.
    fn mod_map(
        conn: &Connection,
        scope: &SnapshotScope,
        qname: &HashMap<i64, String>,
    ) -> Result<BTreeMap<String, BTreeSet<String>>> {
        let q = Query::select()
            .columns([IrModifier::SymbolId, IrModifier::SourceKeyword])
            .from(IrModifier::Table)
            .and_where(Expr::col(IrModifier::SymbolId).in_subquery(scope.symbol_ids()))
            .to_owned();
        let rows = db::fetch(conn, &q, |row| {
            Ok((
                row.get::<_, i64>("symbol_id")?,
                row.get::<_, String>("source_keyword")?,
            ))
        })?;
        Ok(Grouped::by_key(rows.into_iter().collect())
            .into_iter()
            .filter_map(|(id, words)| Some((qname.get(&id)?.clone(), words)))
            .collect())
    }

    /// The symbol under a qualified name, or a panic when the snapshot does not have it.
    pub fn sym(&self, qualified_name: &str) -> &Sym {
        &self.syms[qualified_name]
    }

    /// The kind of a symbol, when the snapshot has it.
    pub fn kind(&self, qualified_name: &str) -> Option<SymbolKind> {
        self.syms.get(qualified_name).and_then(|s| s.kind)
    }

    /// True when the symbol carries the modifier word.
    pub fn has_mod(&self, qualified_name: &str, word: &str) -> bool {
        self.mods
            .get(qualified_name)
            .is_some_and(|m| m.contains(word))
    }

    /// The parameters of a callable, in position order; empty when it has none.
    pub fn params_of(&self, qualified_name: &str) -> &[Param] {
        self.params
            .get(qualified_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// The written supertypes of a symbol; empty when it has none.
    pub fn supers_of(&self, qualified_name: &str) -> &[String] {
        self.supers
            .get(qualified_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// A getter or read-only property, or a field that is final or const. Writers cannot use it.
    pub fn is_read_only(&self, qualified_name: &str) -> bool {
        match self.kind(qualified_name) {
            Some(SymbolKind::Property) => !self.has_mod(qualified_name, "set"),
            _ => self.has_mod(qualified_name, "final") || self.has_mod(qualified_name, "const"),
        }
    }

    /// The written supertypes of every symbol, as the edges of the class hierarchy: each
    /// declaring class name paired with the simple name of its supertype.
    pub fn declared_edges(&self) -> Vec<(String, String)> {
        self.supers
            .iter()
            .filter_map(|(q, texts)| {
                let sub = self.syms.get(q)?;
                Some(
                    texts
                        .iter()
                        .map(|t| (sub.name.clone(), TypeText::simple_name(t)))
                        .collect::<Vec<_>>(),
                )
            })
            .flatten()
            .collect()
    }

    /// Every written type text of the snapshot: parameters, returns, attributes and supertypes.
    pub fn type_texts(&self) -> Vec<&str> {
        self.params
            .values()
            .flatten()
            .map(|p| p.ty.as_str())
            .chain(self.returns.values().map(String::as_str))
            .chain(self.attrs.values().map(String::as_str))
            .chain(self.supers.values().flatten().map(String::as_str))
            .collect()
    }

    /// The names of the top-level classes, interfaces, mixins and enums of the snapshot.
    pub fn top_level_class_names(&self) -> Vec<String> {
        self.syms
            .values()
            .filter(|s| {
                let class_like = matches!(
                    s.kind,
                    Some(
                        SymbolKind::Class
                            | SymbolKind::Interface
                            | SymbolKind::Mixin
                            | SymbolKind::Enum
                    )
                );
                class_like && s.parent.is_none()
            })
            .map(|s| s.name.clone())
            .collect()
    }
}
