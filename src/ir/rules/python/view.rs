//! The Python view of one comparison, read by every Python rule. Griffe's diff compares the two
//! snapshots by member path and only inside the containers it recurses into. The Python adapter
//! has already copied inherited members into their subclass, so a qualified name is the whole
//! lookup for a member.

use crate::ir::rule::{Finding, Rule, SnapshotPair, render};
use crate::ir::schema::{SymbolRow, attributes_of, symbols_of};
use crate::ir::vocab::{SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

/// The Griffe kind a symbol kind is compared as (`gkind`, as the removed Cozo table had it).
/// `None` for kinds Griffe's diff does not compare, and such a symbol never forms a pair.
pub fn griffe_kind(kind: Option<SymbolKind>) -> Option<&'static str> {
    use SymbolKind as K;
    Some(match kind? {
        K::Package => "module",
        K::Class
        | K::Protocol
        | K::Enum
        | K::Mixin
        | K::Struct
        | K::Interface
        | K::Trait
        | K::Union => "class",
        K::Function | K::Method | K::Constructor | K::Property => "function",
        K::Variable | K::Field | K::Constant => "attribute",
        K::TypeAlias => "type_alias",
        _ => return None,
    })
}

/// One snapshot's symbols, indexed by qualified name and by id.
struct Side {
    symbols: Vec<SymbolRow>,
    by_name: HashMap<String, usize>,
    by_id: HashMap<i64, usize>,
    /// Per symbol: public, and every ancestor public too.
    public: Vec<bool>,
}

impl Side {
    fn new(symbols: Vec<SymbolRow>) -> Self {
        let mut by_name = HashMap::new();
        let mut by_id = HashMap::new();
        for (i, s) in symbols.iter().enumerate() {
            by_name.entry(s.qualified_name.clone()).or_insert(i);
            by_id.insert(s.id, i);
        }
        let mut side = Side {
            symbols,
            by_name,
            by_id,
            public: Vec::new(),
        };
        side.public = (0..side.symbols.len())
            .map(|i| side.public_chain(i, 0))
            .collect();
        side
    }

    fn public_chain(&self, index: usize, depth: usize) -> bool {
        let s = &self.symbols[index];
        if s.visibility != Some(Visibility::Public) || depth > self.symbols.len() {
            return false;
        }
        match s.parent_id {
            None => true,
            Some(parent) => self
                .by_id
                .get(&parent)
                .is_some_and(|&p| self.public_chain(p, depth + 1)),
        }
    }

    /// The first symbol with this qualified name, of any depth.
    fn symbol(&self, qualified: &str) -> Option<&SymbolRow> {
        self.by_name.get(qualified).map(|&i| &self.symbols[i])
    }

    /// A member: a symbol with a container, found by its qualified name.
    fn member(&self, qualified: &str) -> Option<&SymbolRow> {
        self.symbol(qualified).filter(|s| s.parent_id.is_some())
    }

    /// The qualified name of a symbol's container.
    fn container_name(&self, s: &SymbolRow) -> Option<&str> {
        s.parent_id
            .and_then(|p| self.by_id.get(&p))
            .map(|&i| self.symbols[i].qualified_name.as_str())
    }
}

/// Qualified names of the containers Griffe recurses into (`okcls` in the Cozo rules): every
/// package on both sides, then every module or class of the same Griffe kind on both sides
/// inside one of those.
fn containers(old: &Side, new: &Side) -> HashSet<String> {
    let mut ok: HashSet<String> = old
        .symbols
        .iter()
        .filter(|s| s.kind == Some(SymbolKind::Package))
        .filter(|s| {
            new.symbol(&s.qualified_name)
                .is_some_and(|n| n.kind == Some(SymbolKind::Package))
        })
        .map(|s| s.qualified_name.clone())
        .collect();
    loop {
        let mut grew = false;
        for s in &old.symbols {
            let Some(parent) = old.container_name(s) else {
                continue;
            };
            if !ok.contains(parent) || ok.contains(&s.qualified_name) {
                continue;
            }
            let Some(n) = new.member(&s.qualified_name) else {
                continue;
            };
            let kind = griffe_kind(s.kind);
            if kind == griffe_kind(n.kind) && matches!(kind, Some("module") | Some("class")) {
                ok.insert(s.qualified_name.clone());
                grew = true;
            }
        }
        if !grew {
            return ok;
        }
    }
}

/// An old public member of a container both sides share, with the new member at its path.
pub struct OldMember<'a> {
    pub old: &'a SymbolRow,
    pub new: Option<&'a SymbolRow>,
}

/// An old member and the new member at the same path, with both Griffe kinds (`pair`).
pub struct Pair<'a> {
    pub old: &'a SymbolRow,
    pub new: &'a SymbolRow,
    pub go: &'static str,
    pub gn: &'static str,
}

/// The two snapshots of one comparison, ready for the Python rules.
pub struct Comparison {
    old: Side,
    new: Side,
    containers: HashSet<String>,
}

impl Comparison {
    pub fn load(conn: &Connection, pair: SnapshotPair) -> Result<Self> {
        let old = Side::new(symbols_of(conn, pair.old)?);
        let new = Side::new(symbols_of(conn, pair.new)?);
        let containers = containers(&old, &new);
        Ok(Comparison {
            old,
            new,
            containers,
        })
    }

    /// Public old members of shared containers, each with its new counterpart if one exists.
    pub fn old_members(&self) -> Vec<OldMember<'_>> {
        self.old
            .symbols
            .iter()
            .enumerate()
            .filter(|(i, _)| self.old.public[*i])
            .filter_map(|(_, s)| {
                let parent = self.old.container_name(s)?;
                if !self.containers.contains(parent) {
                    return None;
                }
                Some(OldMember {
                    old: s,
                    new: self.new.member(&s.qualified_name),
                })
            })
            .collect()
    }

    /// The canonical name of a base written as `text` in `class` (`canon`, as the removed Cozo rules had it). An
    /// import alias in the class's scope wins and names its resolved target. Otherwise a sibling
    /// symbol of that name in the same scope names itself. Otherwise the text stands.
    pub fn canonical_base(
        &self,
        conn: &Connection,
        old: bool,
        class: &SymbolRow,
        text: &str,
    ) -> Result<String> {
        let side = if old { &self.old } else { &self.new };
        let Some(scope) = side.container_name(class) else {
            return Ok(text.to_string());
        };
        let qualified = format!("{scope}.{text}");
        let Some(symbol) = side.symbol(&qualified) else {
            return Ok(text.to_string());
        };
        if let Some(target) = alias_target(conn, symbol.id)? {
            return Ok(target);
        }
        if symbol.kind.is_some() {
            return Ok(qualified);
        }
        Ok(text.to_string())
    }

    /// Old members that have a new counterpart, both with a Griffe kind.
    pub fn pairs(&self) -> Vec<Pair<'_>> {
        self.old_members()
            .into_iter()
            .filter_map(|m| {
                let new = m.new?;
                Some(Pair {
                    old: m.old,
                    new,
                    go: griffe_kind(m.old.kind)?,
                    gn: griffe_kind(new.kind)?,
                })
            })
            .collect()
    }
}

/// The resolved target an import alias symbol records (`ext.alias_of`), if it has one.
fn alias_target(conn: &Connection, symbol_id: i64) -> Result<Option<String>> {
    for attribute in attributes_of(conn, symbol_id)? {
        if attribute.key == "ext.alias_of" {
            return Ok(Some(
                serde_json::from_str::<String>(&attribute.value).unwrap_or(attribute.value),
            ));
        }
    }
    Ok(None)
}

/// The finding for a symbol, with `{detail}` filled from the rule's own detail text.
pub fn finding(rule: &impl Rule, symbol: &SymbolRow, detail: &str) -> Finding {
    let kind = symbol
        .kind
        .map(|k| k.as_str().to_string())
        .unwrap_or_else(|| symbol.source_kind.clone());
    Finding {
        rule: rule.id(),
        severity: rule.severity(),
        symbol: symbol.qualified_name.clone(),
        file: symbol.file.clone(),
        line: symbol.line,
        message: render(
            rule.message(),
            &[
                ("kind", &kind),
                ("symbol", &symbol.qualified_name),
                ("detail", detail),
            ],
        ),
    }
}
