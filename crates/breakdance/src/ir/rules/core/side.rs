//! One loaded side of a comparison: its symbols, public set, method sets, children and lookups.

use super::key::Key;
use super::public_api::PublicApi;
use super::symbol::Symbol;
use crate::ir::rules::core::query::aliases::AliasQuery;
use crate::ir::rules::core::query::params::ParamQuery;
use crate::ir::rules::core::query::shapes::ShapeQuery;
use crate::ir::rules::core::query::signatures::SignatureQuery;
use crate::ir::rules::core::query::symbol_row::SymbolRow;
use crate::ir::rules::core::query::symbols::SymbolQuery;
use crate::ir::vocab::Visibility;
use anyhow::Result;
use rusqlite::Connection;
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Everything one snapshot says about its symbols, with lookups by qualified name. Names are
/// compared through the language's pairing key, so two names with the same key find one symbol.
pub(crate) struct Side {
    symbols: Vec<Symbol>,
    pairing: Key,
    index: HashMap<String, usize>,
    public: HashSet<String>,
    methods: HashMap<String, BTreeSet<String>>,
    children: HashMap<String, Vec<usize>>,
}

impl Side {
    /// Loads one snapshot's symbols with their signatures, parameters, aliases and shapes, indexed
    /// by the pairing key of its language.
    pub(crate) fn load(conn: &Connection, snapshot: i64, pairing: Key) -> Result<Side> {
        let rows = SymbolQuery::new(snapshot).rows(conn)?;
        let signatures = SignatureQuery::new(snapshot).by_symbol(conn)?;
        let params = ParamQuery::new(snapshot).by_symbol(conn)?;
        let aliases = AliasQuery::new(snapshot).symbol_ids(conn)?;
        let shapes = ShapeQuery::new(snapshot).by_symbol(conn)?;
        let api = PublicApi::from_rows(&rows);

        let public = rows
            .iter()
            .filter(|row| api.contains(row.id))
            .map(|row| pairing(&row.qualified).into_owned())
            .collect();
        let methods = Self::method_sets(&rows, pairing);
        let symbols: Vec<Symbol> = rows
            .into_iter()
            .map(|row| {
                let public_api = api.contains(row.id);
                let signature = signatures.get(&row.id).cloned();
                let is_alias = aliases.contains(&row.id);
                let parameters = params.get(&row.id).cloned().unwrap_or_default();
                let shape = shapes.get(&row.id).cloned().unwrap_or_default();
                Symbol::new(row, signature, is_alias, parameters)
                    .with_shape(shape)
                    .with_public_api(public_api)
            })
            .collect();
        Ok(Side::keyed(symbols, public, methods, pairing))
    }

    /// A side made of these symbols compared exactly, the qualified names of the public ones, and
    /// the method names of each container, for tests that build their sides.
    #[cfg(test)]
    pub(crate) fn new(
        symbols: Vec<Symbol>,
        public: HashSet<String>,
        methods: HashMap<String, BTreeSet<String>>,
    ) -> Side {
        Side::keyed(symbols, public, methods, super::key::exact)
    }

    /// A side made of these symbols compared through `pairing`. The public names and the container
    /// names of `methods` are keys already, so the caller reads them with the same `pairing`.
    fn keyed(
        symbols: Vec<Symbol>,
        public: HashSet<String>,
        methods: HashMap<String, BTreeSet<String>>,
        pairing: Key,
    ) -> Side {
        let index = symbols
            .iter()
            .enumerate()
            .map(|(position, symbol)| (pairing(symbol.qualified()).into_owned(), position))
            .collect();
        let children = Self::children_of(&symbols, pairing);
        Side {
            symbols,
            pairing,
            index,
            public,
            methods,
            children,
        }
    }

    /// The key of a qualified name in this snapshot's language: two names with the same key are
    /// the same symbol.
    pub(crate) fn key_of<'a>(&self, name: &'a str) -> Cow<'a, str> {
        (self.pairing)(name)
    }

    /// Groups the positions of the symbols by the key of their enclosing symbol, each group in
    /// load order.
    fn children_of(symbols: &[Symbol], pairing: Key) -> HashMap<String, Vec<usize>> {
        let pairs: Vec<(String, usize)> = symbols
            .iter()
            .enumerate()
            .filter_map(|(position, symbol)| {
                let parent = symbol.parent()?;
                Some((pairing(parent).into_owned(), position))
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        pairs
            .chunk_by(|a, b| a.0 == b.0)
            .map(|group| {
                let positions = group.iter().map(|(_, position)| *position).collect();
                (group[0].0.clone(), positions)
            })
            .collect()
    }

    /// Groups the method names of every container by the key of the container. The method names
    /// are kept as declared.
    fn method_sets(rows: &[SymbolRow], pairing: Key) -> HashMap<String, BTreeSet<String>> {
        let pairs: Vec<(String, String)> = rows
            .iter()
            .filter(|row| row.source_kind == "method")
            .filter_map(|row| {
                let parent = row.parent_name.as_deref()?;
                Some((pairing(parent).into_owned(), row.name.clone()))
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        pairs
            .chunk_by(|a, b| a.0 == b.0)
            .filter_map(|group| {
                let (container, _) = group.first()?;
                let names = group.iter().map(|(_, name)| name.clone()).collect();
                Some((container.clone(), names))
            })
            .collect()
    }

    /// Every symbol of the snapshot, in the order the query returned them.
    pub(crate) fn symbols(&self) -> &[Symbol] {
        &self.symbols
    }

    /// Every symbol of the snapshot once, in qualified-name order. Of two symbols that share a
    /// key, the one `get` returns is kept.
    pub(crate) fn symbols_by_name(&self) -> Vec<&Symbol> {
        let mut found: Vec<&Symbol> = self.index.values().map(|&i| &self.symbols[i]).collect();
        found.sort_by(|a, b| a.qualified().cmp(b.qualified()));
        found
    }

    /// The symbols that name `container` as their enclosing symbol, in load order. They are
    /// found by name, so a container the snapshot no longer declares can still have some.
    pub(crate) fn children(&self, container: &str) -> Vec<&Symbol> {
        self.children
            .get(self.key_of(container).as_ref())
            .map(|positions| positions.iter().map(|&i| &self.symbols[i]).collect())
            .unwrap_or_default()
    }

    /// The symbol that contains `symbol`, when the snapshot declares it.
    pub(crate) fn parent_of(&self, symbol: &Symbol) -> Option<&Symbol> {
        symbol.parent().and_then(|parent| self.get(parent))
    }

    /// Whether the symbol is public and so is every enclosing symbol the snapshot declares. A
    /// symbol whose parent the snapshot does not declare counts as top-level, and a cycle of
    /// parents counts as not public.
    pub(crate) fn is_public_chain(&self, symbol: &Symbol) -> bool {
        self.public_within(symbol, self.symbols.len())
    }

    /// Whether the symbol and its declared parents are public, climbing at most `steps` parents.
    fn public_within(&self, symbol: &Symbol, steps: usize) -> bool {
        symbol.visibility() == Some(Visibility::Public)
            && match self.parent_of(symbol) {
                None => true,
                Some(parent) => steps > 0 && self.public_within(parent, steps - 1),
            }
    }

    /// Every ancestor of the named symbol through any depth: the transitive closure of the
    /// supertype names the snapshot records. A cycle of supertypes ends the walk.
    pub(crate) fn ancestors(&self, qualified: &str) -> BTreeSet<String> {
        self.climb(BTreeSet::from([qualified.to_string()]), BTreeSet::new())
    }

    /// Walks one more level of supertypes from the frontier, keeping only the ancestors not
    /// found yet.
    fn climb(&self, frontier: BTreeSet<String>, found: BTreeSet<String>) -> BTreeSet<String> {
        let fresh: BTreeSet<String> = frontier
            .iter()
            .filter_map(|name| self.get(name))
            .flat_map(|symbol| symbol.shape().supertype_names().iter().cloned())
            .filter(|name| !found.contains(name))
            .collect();
        if fresh.is_empty() {
            return found;
        }
        let found = found.union(&fresh).cloned().collect();
        self.climb(fresh, found)
    }

    /// The symbols of the snapshot that are public API.
    pub(crate) fn public_symbols(&self) -> impl Iterator<Item = &Symbol> {
        self.symbols
            .iter()
            .filter(|s| self.is_public(s.qualified()))
    }

    /// The symbol with this qualified name, when the snapshot declares one.
    pub(crate) fn get(&self, qualified: &str) -> Option<&Symbol> {
        self.index
            .get(self.key_of(qualified).as_ref())
            .map(|&i| &self.symbols[i])
    }

    /// The file and line of the symbol with this qualified name, when the snapshot declares it
    /// with a file. The line is none for a symbol whose source names only its file.
    pub(crate) fn located(&self, qualified: &str) -> Option<(String, Option<i64>)> {
        match self.get(qualified)?.location() {
            (Some(file), line) => Some((file, line)),
            (None, _) => None,
        }
    }

    /// Whether any symbol of the snapshot has this unqualified name.
    pub(crate) fn has_name(&self, name: &str) -> bool {
        self.symbols.iter().any(|symbol| symbol.name() == name)
    }

    /// Whether the snapshot declares a symbol with this qualified name.
    pub(crate) fn declares(&self, qualified: &str) -> bool {
        self.index.contains_key(self.key_of(qualified).as_ref())
    }

    /// Whether the symbol with this qualified name is public API.
    pub(crate) fn is_public(&self, qualified: &str) -> bool {
        self.public.contains(self.key_of(qualified).as_ref())
    }

    /// The method names declared on the given container, when it has any.
    pub(crate) fn methods_of(&self, container: &str) -> Option<&BTreeSet<String>> {
        self.methods.get(self.key_of(container).as_ref())
    }

    /// Whether the container declares the named method, comparing the names through the key.
    pub(crate) fn has_method(&self, container: &str, name: &str) -> bool {
        let wanted = self.key_of(name);
        self.methods_of(container)
            .is_some_and(|names| names.iter().any(|declared| self.key_of(declared) == wanted))
    }

    /// The method names of an interface: its own, and those of every interface it embeds that the
    /// snapshot declares, through any depth. An embedded interface the snapshot does not declare
    /// adds no names it can show, so it is left out.
    pub(crate) fn interface_methods(&self, interface: &str) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut frontier = vec![interface.to_string()];
        while let Some(name) = frontier.pop() {
            if !seen.insert(self.key_of(&name).into_owned()) {
                continue;
            }
            if let Some(own) = self.methods_of(&name) {
                found.extend(own.iter().cloned());
            }
            let Some(symbol) = self.get(&name) else {
                continue;
            };
            for embedded in symbol.shape().supertype_names() {
                if self.get(embedded).is_some_and(Symbol::is_interface) {
                    frontier.push(embedded.clone());
                }
            }
        }
        found
    }

    /// Whether the type `t` satisfies the interface `i`: it has every method `i` requires, its
    /// own and those of the interfaces it embeds. An interface with no recorded methods is
    /// satisfied by any type.
    pub(crate) fn implements(&self, t: &str, i: &str) -> bool {
        self.interface_methods(i)
            .iter()
            .all(|name| self.has_method(t, name))
    }
}

#[cfg(test)]
#[path = "side.test.rs"]
mod tests;
