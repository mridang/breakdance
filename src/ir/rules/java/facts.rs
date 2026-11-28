//! The Java facts the breakage rules read, loaded from one snapshot of the IR. These are the
//! derived relations of the Cozo rule set (`pubsym`, `jmem`, `anc`, `canon`) rebuilt over the
//! typed `ir_` tables: a symbol's container is its `parent_name`, its supertypes are the
//! `ir_relation` rows resolved through `ir_type`, and its modifiers are `ir_modifier`.

use crate::ir::rule::SnapshotPair;
use crate::ir::schema::{IrModifier, IrRelation, IrSignature, IrSymbol, IrType, symbols_of};
use crate::ir::vocab::{Modifier, SymbolKind, Visibility};
use crate::store::db;
use anyhow::Result;
use rusqlite::Connection;
use sea_query::{Expr, ExprTrait, Order, Query};
use std::collections::{HashMap, HashSet};

/// One symbol of one side, keyed by its qualified name.
#[derive(Debug, Clone)]
pub struct Sym {
    pub qualified: String,
    pub name: String,
    pub kind: Option<SymbolKind>,
    pub source_kind: String,
    pub visibility: Option<Visibility>,
    /// Qualified name of the containing symbol; `None` for a top-level symbol.
    pub parent: Option<String>,
    pub modifiers: HashSet<Modifier>,
    /// Canonical text of each supertype, in source order.
    pub supers: Vec<String>,
    /// The written type of a field or constant, as the IR keeps it.
    pub type_text: Option<String>,
    /// The written result type of a method; `None` for a symbol with no signature.
    pub returns: Option<String>,
    /// The constant value of a constant, or the annotation default of an element.
    pub value: Option<String>,
    pub file: Option<String>,
    pub line: Option<i64>,
}

/// A member of a container, keyed the way the Cozo `jmem` relation keys it: `sig` is the symbol
/// id after its first `#` (the whole id when there is none), `id` the declaring symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub sig: String,
    pub id: String,
}

/// The facts of one snapshot.
#[derive(Debug, Default)]
pub struct Side {
    syms: Vec<Sym>,
    index: HashMap<String, usize>,
    children: HashMap<String, Vec<usize>>,
    public: HashSet<String>,
    members: HashMap<String, Vec<Member>>,
    declared: HashMap<(String, String), Vec<String>>,
}

/// Access rank: public > protected > package > private. Used by the narrowing rules.
pub fn rank(v: Option<Visibility>) -> Option<u8> {
    match v? {
        Visibility::Public => Some(3),
        Visibility::Protected => Some(2),
        Visibility::Internal => Some(1),
        Visibility::Private => Some(0),
    }
}

/// The part of a qualified name after its first `#`, or the whole name when it has none.
pub fn sig_of(qualified: &str) -> &str {
    match qualified.find('#') {
        Some(at) => &qualified[at + 1..],
        None => qualified,
    }
}

impl Side {
    /// Reads one snapshot out of the IR tables.
    pub fn load(conn: &Connection, snapshot_id: i64) -> Result<Side> {
        let rows = symbols_of(conn, snapshot_id)?;

        let mut modifiers: HashMap<i64, HashSet<Modifier>> = HashMap::new();
        let mut q = Query::select();
        q.columns([IrModifier::SymbolId, IrModifier::Modifier])
            .from(IrModifier::Table)
            .and_where(Expr::col(IrModifier::SymbolId).in_subquery(symbol_ids(snapshot_id)));
        let found: Vec<(i64, Option<String>)> =
            db::fetch(conn, &q, |row| Ok((row.get(0)?, row.get(1)?)))?;
        for (symbol_id, word) in found {
            if let Some(modifier) = word.and_then(|w| w.parse::<Modifier>().ok()) {
                modifiers.entry(symbol_id).or_default().insert(modifier);
            }
        }

        let mut supers: HashMap<i64, Vec<String>> = HashMap::new();
        let mut q = Query::select();
        q.columns([(IrRelation::Table, IrRelation::SymbolId)])
            .columns([(IrRelation::Table, IrRelation::Position)])
            .column((IrType::Table, IrType::Text))
            .column((IrType::Table, IrType::TargetName))
            .from(IrRelation::Table)
            .inner_join(
                IrType::Table,
                Expr::col((IrType::Table, IrType::Id))
                    .equals((IrRelation::Table, IrRelation::TypeId)),
            )
            .and_where(
                Expr::col((IrRelation::Table, IrRelation::SymbolId))
                    .in_subquery(symbol_ids(snapshot_id)),
            )
            .order_by((IrRelation::Table, IrRelation::SymbolId), Order::Asc)
            .order_by((IrRelation::Table, IrRelation::Position), Order::Asc);
        let relations: Vec<(i64, String, Option<String>)> =
            db::fetch(conn, &q, |row| Ok((row.get(0)?, row.get(2)?, row.get(3)?)))?;
        for (symbol_id, text, target) in relations {
            supers
                .entry(symbol_id)
                .or_default()
                .push(target.unwrap_or(text));
        }

        let types = texts(conn, &symbol_type_query(snapshot_id))?;
        let returns = texts(conn, &signature_returns_query(snapshot_id))?;

        let mut side = Side::default();
        for (i, row) in rows.iter().enumerate() {
            let sym = Sym {
                qualified: row.qualified_name.clone(),
                name: row.name.clone(),
                kind: row.kind,
                source_kind: row.source_kind.clone(),
                visibility: row.visibility,
                parent: row.parent_name.clone(),
                modifiers: modifiers.remove(&row.id).unwrap_or_default(),
                supers: supers.remove(&row.id).unwrap_or_default(),
                type_text: types.get(&row.id).cloned(),
                returns: returns.get(&row.id).cloned(),
                value: row.value.clone(),
                file: row.file.clone(),
                line: row.line,
            };
            side.index.entry(sym.qualified.clone()).or_insert(i);
            if let Some(parent) = &sym.parent {
                side.children.entry(parent.clone()).or_default().push(i);
            }
            side.syms.push(sym);
        }

        side.public = side.public_symbols();
        side.compute_members();
        Ok(side)
    }

    /// Loads both sides of a pair from one connection.
    pub fn pair(conn: &Connection, pair: SnapshotPair) -> Result<(Side, Side)> {
        Ok((Side::load(conn, pair.old)?, Side::load(conn, pair.new)?))
    }

    /// The symbol with this qualified name, if this side has one (the first, when repeated).
    pub fn get(&self, qualified: &str) -> Option<&Sym> {
        self.index.get(qualified).map(|&i| &self.syms[i])
    }

    /// Public symbols whose every ancestor is public too (`pubsym`).
    pub fn is_public(&self, qualified: &str) -> bool {
        self.public.contains(qualified)
    }

    /// Own members of `container` (symbols whose parent is it), in load order.
    pub fn own_members(&self, container: &str) -> Vec<&Sym> {
        self.children
            .get(container)
            .map(|v| v.iter().map(|&i| &self.syms[i]).collect())
            .unwrap_or_default()
    }

    /// The members of `container` as seen from it (`jmem`): its own, then inherited ones.
    pub fn members(&self, container: &str) -> &[Member] {
        self.members
            .get(container)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Whether `container` has a member with this signature.
    pub fn has_member(&self, container: &str, sig: &str) -> bool {
        self.declared
            .contains_key(&(container.to_string(), sig.to_string()))
    }

    /// The declaring ids of the members of `container` with this signature (the same signature can
    /// come from more than one declaration).
    pub fn declarations(&self, container: &str, sig: &str) -> &[String] {
        self.declared
            .get(&(container.to_string(), sig.to_string()))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Every symbol of this side, in load order.
    pub fn symbols(&self) -> &[Sym] {
        &self.syms
    }

    /// Every supertype the symbol reaches, directly or through other supertypes (`anc`).
    pub fn reaches(&self, qualified: &str) -> HashSet<String> {
        let mut seen: HashSet<String> = HashSet::new();
        let mut frontier: Vec<String> = self
            .get(qualified)
            .map(|s| s.supers.clone())
            .unwrap_or_default();
        while let Some(next) = frontier.pop() {
            if !seen.insert(next.clone()) {
                continue;
            }
            if let Some(sym) = self.get(&next) {
                frontier.extend(sym.supers.iter().cloned());
            }
        }
        seen
    }

    fn public_symbols(&self) -> HashSet<String> {
        (0..self.syms.len())
            .filter(|&i| self.chain_is_public(i))
            .map(|i| self.syms[i].qualified.clone())
            .collect()
    }

    /// Public, and every container up to the top level is public too. A container that is not in
    /// the snapshot ends the chain as not public. The walk is bounded by the symbol count, so a
    /// cycle in the parents cannot loop.
    fn chain_is_public(&self, start: usize) -> bool {
        let mut current = start;
        for _ in 0..=self.syms.len() {
            let sym = &self.syms[current];
            if sym.visibility != Some(Visibility::Public) {
                return false;
            }
            match &sym.parent {
                None => return true,
                Some(parent) => match self.index.get(parent) {
                    Some(&next) => current = next,
                    None => return false,
                },
            }
        }
        false
    }

    fn compute_members(&mut self) {
        let mut memo: HashMap<String, Vec<usize>> = HashMap::new();
        let containers: Vec<String> = self.syms.iter().map(|s| s.qualified.clone()).collect();
        let mut members = HashMap::new();
        for container in containers {
            if members.contains_key(&container) {
                continue;
            }
            let effective = self.effective(&container, &mut memo);
            let mut out = Vec::new();
            for i in effective {
                let sym = &self.syms[i];
                let own = sym.parent.as_deref() == Some(container.as_str());
                let inherited_ok = sym.kind != Some(SymbolKind::Constructor)
                    && sym.visibility != Some(Visibility::Private);
                if own || inherited_ok {
                    out.push(Member {
                        sig: sig_of(&sym.qualified).to_string(),
                        id: sym.qualified.clone(),
                    });
                }
            }
            members.insert(container, out);
        }
        for (container, list) in &members {
            for m in list {
                self.declared
                    .entry((container.clone(), m.sig.clone()))
                    .or_default()
                    .push(m.id.clone());
            }
        }
        self.members = members;
    }

    /// Symbol indices that are members of `container`: its own, then those inherited from its
    /// supertypes whose name the container does not declare itself (`eff`).
    fn effective(&self, container: &str, memo: &mut HashMap<String, Vec<usize>>) -> Vec<usize> {
        if let Some(done) = memo.get(container) {
            return done.clone();
        }
        // A cycle in the supertypes ends here instead of recursing forever.
        memo.insert(container.to_string(), Vec::new());
        let own: Vec<usize> = self.children.get(container).cloned().unwrap_or_default();
        let declared: HashSet<&str> = own.iter().map(|&i| self.syms[i].name.as_str()).collect();
        let mut seen: HashSet<usize> = own.iter().copied().collect();
        let mut out = own;
        let supers = self
            .index
            .get(container)
            .map(|&i| self.syms[i].supers.clone())
            .unwrap_or_default();
        for base in supers {
            for i in self.effective(&base, memo) {
                if !declared.contains(self.syms[i].name.as_str()) && seen.insert(i) {
                    out.push(i);
                }
            }
        }
        memo.insert(container.to_string(), out.clone());
        out
    }
}

/// Reads `(id, text)` pairs and keeps the ones with a text.
fn texts(conn: &Connection, q: &sea_query::SelectStatement) -> Result<HashMap<i64, String>> {
    let rows: Vec<(i64, Option<String>)> =
        db::fetch(conn, q, |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, text)| text.map(|t| (id, t)))
        .collect())
}

/// `(symbol id, type text)` for every symbol of the snapshot that has a type.
fn symbol_type_query(snapshot_id: i64) -> sea_query::SelectStatement {
    Query::select()
        .column((IrSymbol::Table, IrSymbol::Id))
        .column((IrType::Table, IrType::Text))
        .from(IrSymbol::Table)
        .inner_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrSymbol::Table, IrSymbol::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot_id))
        .to_owned()
}

/// `(symbol id, result type text)` for every signature of the snapshot that has a result.
fn signature_returns_query(snapshot_id: i64) -> sea_query::SelectStatement {
    Query::select()
        .column((IrSignature::Table, IrSignature::SymbolId))
        .column((IrType::Table, IrType::Text))
        .from(IrSignature::Table)
        .inner_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id))
                .equals((IrSignature::Table, IrSignature::ReturnsTypeId)),
        )
        .and_where(Expr::col(IrSignature::SymbolId).in_subquery(symbol_ids(snapshot_id)))
        .to_owned()
}

/// `SELECT id FROM ir_symbol WHERE snapshot_id = ?`, for use as a subquery.
fn symbol_ids(snapshot_id: i64) -> sea_query::SelectStatement {
    Query::select()
        .column(IrSymbol::Id)
        .from(IrSymbol::Table)
        .and_where(Expr::col(IrSymbol::SnapshotId).eq(snapshot_id))
        .to_owned()
}
