//! The Rust breakage rules. Each one is a cargo-semver-checks lint read from the IR tables; the id
//! is the lint name in upper snake case and the severity follows its `required_update`: Major is
//! breaking, Minor is reported for review. Symbols are matched by qualified name across the two
//! snapshots, and a symbol is public when it and every enclosing symbol are public.
//!
//! The IR has no impl blocks of its own. A trait impl is an `implements` relation on the type it
//! is written for, and a supertrait is an `extends` relation on the trait. Modifiers keep the raw
//! words (`unsafe`, `non_exhaustive`, `default`, `extern "C"`), and attributes keep `ext.*` values
//! as JSON text (`ext.dyn_compatible`, `ext.has_stripped_fields`).
//!
//! Proxies: `TRAIT_NEWLY_SEALED` and `UNCONDITIONALLY_SEALED_TRAIT_BECAME_UNSEALED` infer sealing
//! from crate-path supertraits, and `DERIVE_TRAIT_IMPL_REMOVED` matches a removed manual impl of a
//! derivable trait, because the adapter does not mark `#[automatically_derived]`.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{
    self, IrAttribute, IrModifier, IrRelation, IrSymbol, IrType, SymbolRow, symbols_of,
};
use crate::ir::vocab::Visibility;
use crate::store::db;
use anyhow::Result;
use rusqlite::{Connection, Row};
use sea_query::{Alias, Expr, ExprTrait, Order, Query, SelectStatement};
use std::collections::{BTreeSet, HashMap, HashSet};

/// The Rust breakage rules, in the order cargo-semver-checks lists them: Major first.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        breakage(
            "TRAIT_ADDED_SUPERTRAIT",
            Severity::Breaking,
            "public trait {symbol} gained supertrait {detail}",
            trait_added_supertrait,
        ),
        breakage(
            "TRAIT_NEWLY_SEALED",
            Severity::Breaking,
            "public trait {symbol} became sealed by supertrait {detail}",
            trait_newly_sealed,
        ),
        breakage(
            "TRAIT_NO_LONGER_DYN_COMPATIBLE",
            Severity::Breaking,
            "public trait {symbol} is {detail}",
            trait_no_longer_dyn_compatible,
        ),
        breakage(
            "TRAIT_METHOD_ADDED",
            Severity::Breaking,
            "public trait {symbol} gained required method {detail}",
            trait_method_added,
        ),
        breakage(
            "TRAIT_ASSOCIATED_CONST_ADDED",
            Severity::Breaking,
            "public trait {symbol} gained associated constant {detail} without a default",
            trait_associated_const_added,
        ),
        breakage(
            "TYPE_KIND_CHANGED",
            Severity::Breaking,
            "public type {symbol} changed kind to {detail}",
            type_kind_changed,
        ),
        breakage(
            "VISIBILITY_NARROWED",
            Severity::Breaking,
            "public {symbol} was narrowed to {detail}",
            visibility_narrowed,
        ),
        breakage(
            "SUPERTRAIT_REMOVED",
            Severity::Breaking,
            "public trait {symbol} lost supertrait {detail}",
            supertrait_removed,
        ),
        breakage(
            "TYPE_CHANGED",
            Severity::Breaking,
            "public {symbol} changed type: {detail}",
            type_changed,
        ),
        breakage(
            "PARAMETER_REMOVED",
            Severity::Breaking,
            "public {symbol} lost parameter {detail}",
            parameter_removed,
        ),
        breakage(
            "PARAMETER_ADDED_REQUIRED",
            Severity::Breaking,
            "public {symbol} gained required parameter {detail}",
            parameter_added_required,
        ),
        breakage(
            "PARAMETER_CHANGED_TYPE",
            Severity::Breaking,
            "public {symbol} changed parameter {detail}",
            parameter_changed_type,
        ),
        breakage(
            "RETURN_CHANGED_TYPE",
            Severity::Breaking,
            "public {symbol} changed result type: {detail}",
            return_changed_type,
        ),
        breakage(
            "ENUM_VARIANT_ADDED",
            Severity::Breaking,
            "public enum {symbol} gained variant {detail}",
            enum_variant_added,
        ),
        breakage(
            "ENUM_MARKED_NON_EXHAUSTIVE",
            Severity::Breaking,
            "public enum {symbol} was marked non_exhaustive",
            enum_marked_non_exhaustive,
        ),
        breakage(
            "FUNCTION_UNSAFE_ADDED",
            Severity::Breaking,
            "public function {symbol} became unsafe",
            function_unsafe_added,
        ),
        breakage(
            "FUNCTION_CHANGED_ABI",
            Severity::Breaking,
            "public function {symbol} changed ABI: {detail}",
            function_changed_abi,
        ),
        breakage(
            "DERIVE_TRAIT_IMPL_REMOVED",
            Severity::Breaking,
            "public type {symbol} no longer implements derived trait {detail}",
            derive_trait_impl_removed,
        ),
        breakage(
            "COPY_IMPL_ADDED",
            Severity::Breaking,
            "public type {symbol} now implements Copy: {detail}",
            copy_impl_added,
        ),
        breakage(
            "EXHAUSTIVE_STRUCT_ADDED",
            Severity::Review,
            "public struct {symbol} was added without private fields or non_exhaustive",
            exhaustive_struct_added,
        ),
        breakage(
            "EXHAUSTIVE_STRUCT_WITH_PRIVATE_FIELDS_ADDED",
            Severity::Review,
            "public struct {symbol} was added with private fields and without non_exhaustive",
            exhaustive_struct_with_private_fields_added,
        ),
        breakage(
            "EXHAUSTIVE_ENUM_ADDED",
            Severity::Review,
            "public enum {symbol} was added without non_exhaustive",
            exhaustive_enum_added,
        ),
        breakage(
            "FUNCTION_ADDED",
            Severity::Review,
            "public function {symbol} was added",
            function_added,
        ),
        breakage(
            "UNION_ADDED",
            Severity::Review,
            "public union {symbol} was added",
            union_added,
        ),
        breakage(
            "TYPE_MARKED_DEPRECATED",
            Severity::Review,
            "public type {symbol} was marked deprecated",
            type_marked_deprecated,
        ),
        breakage(
            "TRAIT_MARKED_DEPRECATED",
            Severity::Review,
            "public trait {symbol} was marked deprecated",
            trait_marked_deprecated,
        ),
        breakage(
            "FUNCTION_MARKED_DEPRECATED",
            Severity::Review,
            "public function {symbol} was marked deprecated",
            function_marked_deprecated,
        ),
        breakage(
            "ENUM_VARIANT_MARKED_DEPRECATED",
            Severity::Review,
            "public enum variant {symbol} was marked deprecated",
            enum_variant_marked_deprecated,
        ),
        breakage(
            "ENUM_NO_LONGER_NON_EXHAUSTIVE",
            Severity::Review,
            "public enum {symbol} is no longer non_exhaustive",
            enum_no_longer_non_exhaustive,
        ),
        breakage(
            "FUNCTION_NO_LONGER_UNSAFE",
            Severity::Review,
            "public function {symbol} is no longer unsafe",
            function_no_longer_unsafe,
        ),
        breakage(
            "UNCONDITIONALLY_SEALED_TRAIT_BECAME_UNSEALED",
            Severity::Review,
            "public trait {symbol} lost sealing supertrait {detail}",
            unconditionally_sealed_trait_became_unsealed,
        ),
        breakage(
            "CONSTANT_VALUE_CHANGED",
            Severity::Review,
            "public {symbol} changed value: {detail}",
            constant_value_changed,
        ),
    ]
}

fn breakage(
    id: &'static str,
    severity: Severity,
    message: &'static str,
    compare: fn(&Side, &Side) -> Vec<Hit>,
) -> Box<dyn Rule> {
    Box::new(Breakage {
        id,
        severity,
        message,
        compare,
    })
}

/// One lint. `compare` reads both sides and returns the places where the public API changed.
struct Breakage {
    id: &'static str,
    severity: Severity,
    message: &'static str,
    compare: fn(&Side, &Side) -> Vec<Hit>,
}

/// One place a lint fired. `symbol` is the qualified name the message names; `detail` is the
/// lint's own words for the change.
struct Hit {
    symbol: String,
    detail: String,
    file: Option<String>,
    line: Option<i64>,
}

impl Rule for Breakage {
    fn id(&self) -> &'static str {
        self.id
    }

    fn severity(&self) -> Severity {
        self.severity
    }

    fn message(&self) -> &'static str {
        self.message
    }

    fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
        let old = Side::load(conn, pair.old)?;
        let new = Side::load(conn, pair.new)?;
        Ok((self.compare)(&old, &new)
            .into_iter()
            .map(|hit| Finding {
                rule: self.id,
                severity: self.severity,
                message: render(
                    self.message,
                    &[("symbol", &hit.symbol), ("detail", &hit.detail)],
                ),
                symbol: hit.symbol,
                file: hit.file,
                line: hit.line,
            })
            .collect())
    }
}

/// One symbol of a snapshot, with the facts the Rust rules compare.
struct Symbol {
    qualified: String,
    name: String,
    source_kind: String,
    parent: Option<String>,
    value: Option<String>,
    deprecated: bool,
    file: Option<String>,
    line: Option<i64>,
    modifiers: BTreeSet<String>,
    attrs: HashMap<String, String>,
    /// `(relation word, written type)` for every supertype and trait impl of this symbol.
    relations: Vec<(String, String)>,
}

impl Symbol {
    fn is_callable(&self) -> bool {
        matches!(self.source_kind.as_str(), "function" | "method")
    }

    fn has(&self, modifier: &str) -> bool {
        self.modifiers.contains(modifier)
    }

    fn attr(&self, key: &str) -> Option<&str> {
        self.attrs.get(key).map(String::as_str)
    }

    fn is_non_exhaustive(&self) -> bool {
        self.has("non_exhaustive")
    }

    fn has_stripped_fields(&self) -> bool {
        self.attr("ext.has_stripped_fields") == Some("true")
    }

    /// The written type of every relation with this word, in snapshot order.
    fn related(&self, relation: &str) -> Vec<&str> {
        self.relations
            .iter()
            .filter(|(word, _)| word == relation)
            .map(|(_, text)| text.as_str())
            .collect()
    }
}

/// One snapshot as the Rust rules see it.
struct Side {
    symbols: Vec<Symbol>,
    index: HashMap<String, usize>,
    /// Qualified names of the public symbols (public, with every enclosing symbol public too).
    public: HashSet<String>,
    /// Every symbol name in the snapshot, unqualified.
    names: HashSet<String>,
    /// Qualified names of the symbols whose visibility is crate-only (`pub(crate)`).
    internal: HashSet<String>,
    /// Written type of each symbol that has one (fields, constants, statics), by qualified name.
    types: HashMap<String, String>,
    /// Name and written type of each parameter of each function and method, by qualified name.
    params: HashMap<String, Vec<(String, Option<String>)>>,
    /// Written return type of each function and method that declares one, by qualified name.
    returns: HashMap<String, String>,
}

impl Side {
    fn load(conn: &Connection, snapshot: i64) -> Result<Side> {
        let rows = symbols_of(conn, snapshot)?;
        let public = public_ids(&rows);
        let mut modifiers = group(modifier_rows(conn, snapshot)?);
        let mut attrs = attribute_rows(conn, snapshot)?;
        let mut relations = relation_rows(conn, snapshot)?;

        let mut side = Side {
            symbols: Vec::with_capacity(rows.len()),
            index: HashMap::with_capacity(rows.len()),
            public: HashSet::new(),
            names: HashSet::new(),
            internal: HashSet::new(),
            types: HashMap::new(),
            params: HashMap::new(),
            returns: HashMap::new(),
        };
        for row in rows {
            if public.contains(&row.id) {
                side.public.insert(row.qualified_name.clone());
            }
            if row.visibility == Some(Visibility::Internal) {
                side.internal.insert(row.qualified_name.clone());
            }
            if let Some(ty) = row.type_id {
                let text = schema::type_row(conn, ty)?.text;
                side.types.insert(row.qualified_name.clone(), text);
            }
            if matches!(row.source_kind.as_str(), "function" | "method") {
                let mut params = Vec::new();
                for p in schema::params_of(conn, row.id)? {
                    let ty = match p.type_id {
                        Some(ty) => Some(schema::type_row(conn, ty)?.text),
                        None => None,
                    };
                    params.push((p.name, ty));
                }
                side.params.insert(row.qualified_name.clone(), params);
                let returns = schema::signature_of(conn, row.id)?.and_then(|s| s.returns_type_id);
                if let Some(ty) = returns {
                    let text = schema::type_row(conn, ty)?.text;
                    side.returns.insert(row.qualified_name.clone(), text);
                }
            }
            side.names.insert(row.name.clone());
            let attrs = attrs.remove(&row.id).unwrap_or_default();
            side.index
                .insert(row.qualified_name.clone(), side.symbols.len());
            side.symbols.push(Symbol {
                relations: relations.remove(&row.id).unwrap_or_default(),
                modifiers: modifiers
                    .remove(&row.id)
                    .unwrap_or_default()
                    .into_iter()
                    .collect(),
                attrs,
                qualified: row.qualified_name,
                name: row.name,
                source_kind: row.source_kind,
                parent: row.parent_name.filter(|p| !p.is_empty()),
                value: row.value.filter(|v| !v.is_empty()),
                deprecated: row.deprecated,
                file: row.file,
                line: row.line,
            });
        }
        Ok(side)
    }

    fn get(&self, qualified: &str) -> Option<&Symbol> {
        self.index.get(qualified).map(|&i| &self.symbols[i])
    }
}

/// Both sides of every symbol that is public on both sides, keyed by qualified name.
fn public_pairs<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Symbol, &'a Symbol)> {
    old.symbols
        .iter()
        .filter(|s| old.public.contains(&s.qualified) && new.public.contains(&s.qualified))
        .filter_map(|o| new.get(&o.qualified).map(|n| (o, n)))
        .collect()
}

/// The public-on-both-sides pairs of one source kind.
fn pairs_of<'a>(old: &'a Side, new: &'a Side, kinds: &[&str]) -> Vec<(&'a Symbol, &'a Symbol)> {
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, _)| kinds.contains(&o.source_kind.as_str()))
        .collect()
}

/// The new symbols that are not in the old snapshot, of one source kind, and public in the new.
fn added<'a>(old: &'a Side, new: &'a Side, kinds: &[&str]) -> Vec<&'a Symbol> {
    new.symbols
        .iter()
        .filter(|s| {
            kinds.contains(&s.source_kind.as_str())
                && new.public.contains(&s.qualified)
                && !old.index.contains_key(&s.qualified)
        })
        .collect()
}

/// The last path segment of a written type with its generic arguments dropped, so `std::fmt::Debug`
/// and `core::fmt::Debug` both give `Debug`.
fn last_segment(path: &str) -> &str {
    let base = path.split('<').next().unwrap_or(path);
    base.rsplit("::").next().unwrap_or(base).trim()
}

/// A path written with a crate name other than std, core or alloc.
fn is_crate_path(path: &str) -> bool {
    path.contains("::")
        && !path.starts_with("std::")
        && !path.starts_with("core::")
        && !path.starts_with("alloc::")
}

fn last_segments<'a>(texts: &[&'a str]) -> HashSet<&'a str> {
    texts.iter().map(|t| last_segment(t)).collect()
}

fn hit(located: &Symbol, symbol: &str, detail: String) -> Hit {
    Hit {
        symbol: symbol.to_string(),
        detail,
        file: located.file.clone(),
        line: located.line,
    }
}

/// cargo trait_added_supertrait: a public trait that exists on both sides gained a supertrait.
fn trait_added_supertrait(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["trait"]) {
        let before = last_segments(&o.related("extends"));
        for text in n.related("extends") {
            if !before.contains(last_segment(text)) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}

/// cargo trait_newly_sealed (PROXY): an added supertrait written as a crate path whose name has no
/// symbol in the new snapshot. The adapter does not emit private-in-public traits such as `Sealed`.
fn trait_newly_sealed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["trait"]) {
        let before = last_segments(&o.related("extends"));
        for text in n.related("extends") {
            let name = last_segment(text);
            if !before.contains(name) && is_crate_path(text) && !new.names.contains(name) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}

/// cargo trait_no_longer_dyn_compatible: `ext.dyn_compatible` went from true to false.
fn trait_no_longer_dyn_compatible(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["trait"])
        .into_iter()
        .filter(|(o, n)| {
            o.attr("ext.dyn_compatible") == Some("true")
                && n.attr("ext.dyn_compatible") == Some("false")
        })
        .map(|(_, n)| hit(n, &n.qualified, "no longer dyn compatible".into()))
        .collect()
}

/// The members of each public trait or enum that exist on both sides, keyed by the container.
fn members_of_pairs<'a>(
    old: &'a Side,
    new: &'a Side,
    container_kinds: &[&str],
) -> Vec<(&'a Symbol, &'a Symbol, &'a Symbol)> {
    let containers: HashMap<&str, (&Symbol, &Symbol)> = pairs_of(old, new, container_kinds)
        .into_iter()
        .map(|(o, n)| (o.qualified.as_str(), (o, n)))
        .collect();
    new.symbols
        .iter()
        .filter_map(|m| {
            let parent = m.parent.as_deref()?;
            let (o, n) = containers.get(parent)?;
            Some((*o, *n, m))
        })
        .collect()
}

/// cargo trait_method_added: a method was added to a public trait without a default body.
fn trait_method_added(old: &Side, new: &Side) -> Vec<Hit> {
    members_of_pairs(old, new, &["trait"])
        .into_iter()
        .filter(|(_, _, m)| {
            m.is_callable() && !old.index.contains_key(&m.qualified) && !m.has("default")
        })
        .map(|(_, n, m)| hit(m, &n.qualified, m.name.clone()))
        .collect()
}

/// cargo trait_associated_const_added: a constant was added to a public trait with no default.
fn trait_associated_const_added(old: &Side, new: &Side) -> Vec<Hit> {
    members_of_pairs(old, new, &["trait"])
        .into_iter()
        .filter(|(_, _, m)| {
            m.source_kind == "constant"
                && !old.index.contains_key(&m.qualified)
                && m.value.is_none()
        })
        .map(|(_, n, m)| hit(m, &n.qualified, m.name.clone()))
        .collect()
}

/// cargo enum_variant_added: a variant was added to a public enum that is exhaustive on both sides.
fn enum_variant_added(old: &Side, new: &Side) -> Vec<Hit> {
    members_of_pairs(old, new, &["enum"])
        .into_iter()
        .filter(|(o, n, _)| !o.is_non_exhaustive() && !n.is_non_exhaustive())
        .filter(|(_, _, m)| m.source_kind == "enum_case" && !old.index.contains_key(&m.qualified))
        .map(|(_, n, m)| hit(m, &n.qualified, m.name.clone()))
        .collect()
}

/// cargo enum_marked_non_exhaustive: `#[non_exhaustive]` was added to a public enum.
fn enum_marked_non_exhaustive(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["enum"])
        .into_iter()
        .filter(|(o, n)| !o.is_non_exhaustive() && n.is_non_exhaustive())
        .map(|(_, n)| hit(n, &n.qualified, n.name.clone()))
        .collect()
}

/// cargo function_unsafe_added: a public function or method became unsafe.
fn function_unsafe_added(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["function", "method"])
        .into_iter()
        .filter(|(o, n)| !o.has("unsafe") && n.has("unsafe"))
        .map(|(_, n)| hit(n, &n.qualified, n.name.clone()))
        .collect()
}

/// cargo function_changed_abi: the extern ABI modifier was removed, or one was added.
fn function_changed_abi(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["function", "method"]) {
        for word in o.modifiers.iter().filter(|w| w.starts_with("extern")) {
            if !n.has(word) {
                hits.push(hit(n, &n.qualified, word.clone()));
            }
        }
        for word in n.modifiers.iter().filter(|w| w.starts_with("extern")) {
            if !o.has(word) {
                hits.push(hit(n, &n.qualified, word.clone()));
            }
        }
    }
    hits
}

/// The std traits that `#[derive]` writes, by last path segment.
const DERIVABLE: [&str; 9] = [
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Hash",
    "PartialEq",
    "Eq",
    "PartialOrd",
    "Ord",
];

/// cargo derive_trait_impl_removed (PROXY): a type stopped implementing a derivable std trait.
fn derive_trait_impl_removed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["struct", "enum", "union"]) {
        let kept = last_segments(&n.related("implements"));
        for text in o.related("implements") {
            let name = last_segment(text);
            if DERIVABLE.contains(&name) && !kept.contains(name) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}

/// cargo copy_impl_added: a struct, enum or union started implementing Copy.
fn copy_impl_added(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["struct", "enum", "union"]) {
        let before = last_segments(&o.related("implements"));
        for text in n.related("implements") {
            if last_segment(text) == "Copy" && !before.contains("Copy") {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}

/// cargo exhaustive_struct_added: a new public struct with no private fields and no non_exhaustive.
fn exhaustive_struct_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["struct"])
        .into_iter()
        .filter(|s| !s.is_non_exhaustive() && !s.has_stripped_fields())
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}

/// cargo exhaustive_struct_with_private_fields_added: a new public struct with private fields.
fn exhaustive_struct_with_private_fields_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["struct"])
        .into_iter()
        .filter(|s| !s.is_non_exhaustive() && s.has_stripped_fields())
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}

/// cargo exhaustive_enum_added: a new public enum without non_exhaustive.
fn exhaustive_enum_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["enum"])
        .into_iter()
        .filter(|s| !s.is_non_exhaustive())
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}

/// cargo function_added: a new public free function, its parent the package root.
fn function_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["function"])
        .into_iter()
        .filter(|s| {
            s.parent
                .as_deref()
                .and_then(|p| new.get(p))
                .is_some_and(|p| p.source_kind == "package")
        })
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}

/// cargo union_added: a new public union.
fn union_added(old: &Side, new: &Side) -> Vec<Hit> {
    added(old, new, &["union"])
        .into_iter()
        .map(|s| hit(s, &s.qualified, s.name.clone()))
        .collect()
}

/// A symbol that became deprecated between the snapshots.
fn newly_deprecated<'a>(old: &'a Side, new: &'a Side, kinds: &[&str]) -> Vec<&'a Symbol> {
    pairs_of(old, new, kinds)
        .into_iter()
        .filter(|(o, n)| !o.deprecated && n.deprecated)
        .map(|(_, n)| n)
        .collect()
}

/// cargo type_marked_deprecated: a struct, enum, union or type alias was newly deprecated.
fn type_marked_deprecated(old: &Side, new: &Side) -> Vec<Hit> {
    newly_deprecated(old, new, &["struct", "enum", "union", "type_alias"])
        .into_iter()
        .map(|n| hit(n, &n.qualified, n.name.clone()))
        .collect()
}

/// cargo trait_marked_deprecated: a trait was newly deprecated.
fn trait_marked_deprecated(old: &Side, new: &Side) -> Vec<Hit> {
    newly_deprecated(old, new, &["trait"])
        .into_iter()
        .map(|n| hit(n, &n.qualified, n.name.clone()))
        .collect()
}

/// cargo function_marked_deprecated: a free function was newly deprecated.
fn function_marked_deprecated(old: &Side, new: &Side) -> Vec<Hit> {
    newly_deprecated(old, new, &["function"])
        .into_iter()
        .map(|n| hit(n, &n.qualified, n.name.clone()))
        .collect()
}

/// cargo enum_variant_marked_deprecated: an enum variant was newly deprecated.
fn enum_variant_marked_deprecated(old: &Side, new: &Side) -> Vec<Hit> {
    newly_deprecated(old, new, &["enum_case"])
        .into_iter()
        .map(|n| hit(n, &n.qualified, n.name.clone()))
        .collect()
}

/// cargo enum_no_longer_non_exhaustive: `#[non_exhaustive]` was removed from an enum.
fn enum_no_longer_non_exhaustive(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["enum"])
        .into_iter()
        .filter(|(o, n)| o.is_non_exhaustive() && !n.is_non_exhaustive())
        .map(|(_, n)| hit(n, &n.qualified, n.name.clone()))
        .collect()
}

/// cargo function_no_longer_unsafe: a public function or method stopped being unsafe.
fn function_no_longer_unsafe(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["function", "method"])
        .into_iter()
        .filter(|(o, n)| o.has("unsafe") && !n.has("unsafe"))
        .map(|(_, n)| hit(n, &n.qualified, n.name.clone()))
        .collect()
}

/// cargo unconditionally_sealed_trait_became_unsealed (PROXY): a trait lost a crate-path supertrait
/// whose name has no symbol in the old snapshot.
fn unconditionally_sealed_trait_became_unsealed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["trait"]) {
        let kept = last_segments(&n.related("extends"));
        for text in o.related("extends") {
            let name = last_segment(text);
            if is_crate_path(text) && !old.names.contains(name) && !kept.contains(name) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}

/// A public type whose kind changed between struct, enum, union and trait.
fn type_kind_changed(old: &Side, new: &Side) -> Vec<Hit> {
    const TYPES: &[&str] = &["struct", "enum", "union", "trait"];
    public_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| {
            o.source_kind != n.source_kind
                && TYPES.contains(&o.source_kind.as_str())
                && TYPES.contains(&n.source_kind.as_str())
        })
        .map(|(_, n)| hit(n, &n.qualified, n.source_kind.clone()))
        .collect()
}

/// A public item that the new snapshot makes crate-visible only (`pub` to `pub(crate)`).
fn visibility_narrowed(old: &Side, new: &Side) -> Vec<Hit> {
    old.symbols
        .iter()
        .filter(|o| old.public.contains(&o.qualified) && new.internal.contains(&o.qualified))
        .filter_map(|o| new.get(&o.qualified))
        .map(|n| hit(n, &n.qualified, "pub(crate)".to_string()))
        .collect()
}

/// A public trait that lost a supertrait it had.
fn supertrait_removed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["trait"]) {
        let after = last_segments(&n.related("extends"));
        for text in o.related("extends") {
            if !after.contains(last_segment(text)) {
                hits.push(hit(n, &n.qualified, text.to_string()));
            }
        }
    }
    hits
}

/// A public field, constant or static whose written type changed.
fn type_changed(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["field", "constant", "variable"])
        .into_iter()
        .filter_map(|(o, n)| {
            let from = old.types.get(&o.qualified)?;
            let to = new.types.get(&n.qualified)?;
            (from != to).then(|| hit(n, &n.qualified, format!("from {from} to {to}")))
        })
        .collect()
}

/// The parameters of a function or method, by position; empty when it has none recorded.
fn params_text<'a>(side: &'a Side, qualified: &str) -> &'a [(String, Option<String>)] {
    side.params.get(qualified).map_or(&[], Vec::as_slice)
}

/// A public function or method that the new snapshot drops parameters from the end of.
fn parameter_removed(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["function", "method"]) {
        let after = params_text(new, &n.qualified);
        for (name, _) in params_text(old, &o.qualified).iter().skip(after.len()) {
            hits.push(hit(n, &n.qualified, name.clone()));
        }
    }
    hits
}

/// A public function or method that gained a parameter, which is always required in Rust.
fn parameter_added_required(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["function", "method"]) {
        let before = params_text(old, &o.qualified);
        for (name, _) in params_text(new, &n.qualified).iter().skip(before.len()) {
            hits.push(hit(n, &n.qualified, name.clone()));
        }
    }
    hits
}

/// A public function or method whose parameter at the same position changed its written type.
fn parameter_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    let mut hits = Vec::new();
    for (o, n) in pairs_of(old, new, &["function", "method"]) {
        let after = params_text(new, &n.qualified);
        for ((name, from), (_, to)) in params_text(old, &o.qualified).iter().zip(after) {
            if let (Some(from), Some(to)) = (from, to) {
                if from != to {
                    hits.push(hit(n, &n.qualified, format!("{name} from {from} to {to}")));
                }
            }
        }
    }
    hits
}

/// A public function or method whose declared return type changed.
fn return_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["function", "method"])
        .into_iter()
        .filter_map(|(o, n)| {
            let from = old.returns.get(&o.qualified)?;
            let to = new.returns.get(&n.qualified)?;
            (from != to).then(|| hit(n, &n.qualified, format!("from {from} to {to}")))
        })
        .collect()
}

/// A public constant whose value changed.
fn constant_value_changed(old: &Side, new: &Side) -> Vec<Hit> {
    pairs_of(old, new, &["constant"])
        .into_iter()
        .filter_map(|(o, n)| match (&o.value, &n.value) {
            (Some(from), Some(to)) if from != to => {
                Some(hit(n, &n.qualified, format!("from {from} to {to}")))
            }
            _ => None,
        })
        .collect()
}

/// The public set: a symbol is public when its own visibility and every enclosing symbol's are
/// public. A parent that is not in the snapshot makes its children non-public.
fn public_ids(rows: &[SymbolRow]) -> HashSet<i64> {
    let by_id: HashMap<i64, &SymbolRow> = rows.iter().map(|r| (r.id, r)).collect();
    let mut memo = HashMap::new();
    rows.iter()
        .filter(|r| is_public(r.id, &by_id, &mut memo))
        .map(|r| r.id)
        .collect()
}

fn is_public(id: i64, by_id: &HashMap<i64, &SymbolRow>, memo: &mut HashMap<i64, bool>) -> bool {
    if let Some(&known) = memo.get(&id) {
        return known;
    }
    let Some(row) = by_id.get(&id) else {
        return false;
    };
    let own = row.visibility == Some(Visibility::Public);
    let enclosing = match (&row.parent_name, row.parent_id) {
        (None, _) => true,
        (Some(name), _) if name.is_empty() => true,
        (Some(_), Some(parent)) => is_public(parent, by_id, memo),
        (Some(_), None) => false,
    };
    let result = own && enclosing;
    memo.insert(id, result);
    result
}

/// Groups `(symbol id, value)` rows into a list of values per symbol.
fn group<V>(rows: Vec<(i64, V)>) -> HashMap<i64, Vec<V>> {
    let mut by_symbol: HashMap<i64, Vec<V>> = HashMap::new();
    for (symbol, value) in rows {
        by_symbol.entry(symbol).or_default().push(value);
    }
    by_symbol
}

fn modifier_rows(conn: &Connection, snapshot: i64) -> Result<Vec<(i64, String)>> {
    let rows = db::fetch(conn, &modifier_query(snapshot), |row| {
        Ok((
            row.get::<_, i64>("symbol_id")?,
            row.get::<_, Option<String>>("word")?,
        ))
    })?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, word)| word.map(|w| (id, w)))
        .collect())
}

/// The raw modifier words of every symbol of the snapshot, in position order.
fn modifier_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrModifier::Table, IrModifier::SymbolId))
        .expr_as(
            Expr::col((IrModifier::Table, IrModifier::SourceKeyword)),
            Alias::new("word"),
        )
        .from(IrModifier::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrModifier::Table, IrModifier::SymbolId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrModifier::Table, IrModifier::SymbolId), Order::Asc)
        .order_by((IrModifier::Table, IrModifier::Position), Order::Asc);
    q
}

/// The attributes of every symbol of the snapshot, by key.
fn attribute_rows(
    conn: &Connection,
    snapshot: i64,
) -> Result<HashMap<i64, HashMap<String, String>>> {
    let rows = db::fetch(conn, &attribute_query(snapshot), |row| {
        Ok((
            row.get::<_, i64>("symbol_id")?,
            (row.get::<_, String>("key")?, row.get::<_, String>("value")?),
        ))
    })?;
    let mut by_symbol: HashMap<i64, HashMap<String, String>> = HashMap::new();
    for (symbol, (key, value)) in rows {
        by_symbol.entry(symbol).or_default().insert(key, value);
    }
    Ok(by_symbol)
}

fn attribute_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrAttribute::Table, IrAttribute::SymbolId))
        .column((IrAttribute::Table, IrAttribute::Key))
        .column((IrAttribute::Table, IrAttribute::Value))
        .from(IrAttribute::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrAttribute::Table, IrAttribute::SymbolId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot));
    q
}

/// The relations of every symbol of the snapshot as `(relation word, written type)`, in position
/// order.
fn relation_rows(conn: &Connection, snapshot: i64) -> Result<HashMap<i64, Vec<(String, String)>>> {
    let rows = db::fetch(conn, &relation_query(snapshot), relation_row)?;
    Ok(group(rows))
}

fn relation_row(row: &Row<'_>) -> rusqlite::Result<(i64, (String, String))> {
    Ok((
        row.get("symbol_id")?,
        (
            row.get("relation")?,
            row.get::<_, Option<String>>("type_text")?
                .unwrap_or_default(),
        ),
    ))
}

fn relation_query(snapshot: i64) -> SelectStatement {
    let mut q = Query::select();
    q.column((IrRelation::Table, IrRelation::SymbolId))
        .expr_as(
            Expr::col((IrRelation::Table, IrRelation::SourceRelation)),
            Alias::new("relation"),
        )
        .expr_as(
            Expr::col((IrType::Table, IrType::Text)),
            Alias::new("type_text"),
        )
        .from(IrRelation::Table)
        .inner_join(
            IrSymbol::Table,
            Expr::col((IrSymbol::Table, IrSymbol::Id))
                .equals((IrRelation::Table, IrRelation::SymbolId)),
        )
        .left_join(
            IrType::Table,
            Expr::col((IrType::Table, IrType::Id)).equals((IrRelation::Table, IrRelation::TypeId)),
        )
        .and_where(Expr::col((IrSymbol::Table, IrSymbol::SnapshotId)).eq(snapshot))
        .order_by((IrRelation::Table, IrRelation::SymbolId), Order::Asc)
        .order_by((IrRelation::Table, IrRelation::Position), Order::Asc);
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::load::load;
    use crate::languages::rust::adapt;
    use crate::model::{Deprecation, Snapshot, Supertype, TypeRef};
    use sea_query::{ExplainStatement, SqliteQueryBuilder};
    use serde_json::json;

    const SAMPLE: &str = include_str!("../../../languages/rust/fixtures/samples/sample_api.json");

    fn sample() -> Snapshot {
        adapt(SAMPLE).unwrap()
    }

    fn symbol_mut<'a>(snap: &'a mut Snapshot, id: &str) -> &'a mut crate::model::Symbol {
        snap.symbols
            .iter_mut()
            .find(|s| s.id == id)
            .unwrap_or_else(|| panic!("{id} not in the sample"))
    }

    /// Adds a copy of the symbol `from` under a new qualified name and parent, with no modifiers,
    /// supertypes, deprecation, annotations or stripped-field marker. Callers set what they need.
    fn add_like(snap: &mut Snapshot, from: &str, id: &str, parent: &str) {
        let mut sym = symbol_mut(snap, from).clone();
        sym.id = id.to_string();
        sym.name = id.rsplit("::").next().unwrap().to_string();
        sym.parent = Some(parent.to_string());
        sym.modifiers.clear();
        sym.supertypes.clear();
        sym.deprecated = None;
        sym.ext.remove("has_stripped_fields");
        sym.annotations.clear();
        snap.symbols.push(sym);
    }

    fn deprecated() -> Option<Deprecation> {
        Some(Deprecation {
            message: None,
            since: None,
            for_removal: false,
        })
    }

    /// Runs the rule with this id on the two snapshots, both loaded into one database.
    fn run(rule: &str, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let old_id = load(&mut conn, old).unwrap();
        let new_id = load(&mut conn, new).unwrap();
        let rules = rules();
        let found = rules.iter().find(|r| r.id() == rule).unwrap();
        found
            .check(
                &conn,
                SnapshotPair {
                    old: old_id,
                    new: new_id,
                },
            )
            .unwrap()
    }

    /// Asserts exactly one finding, of this rule, about this symbol, with this severity.
    fn assert_one(findings: &[Finding], rule: &str, symbol: &str, severity: Severity) {
        assert_eq!(findings.len(), 1, "{rule}: {findings:?}");
        assert_eq!(findings[0].rule, rule);
        assert_eq!(findings[0].symbol, symbol);
        assert_eq!(findings[0].severity, severity);
    }

    fn extends(ty: &str) -> Supertype {
        Supertype {
            relation: "extends".into(),
            ty: TypeRef::text(ty),
        }
    }

    fn implements(ty: &str) -> Supertype {
        Supertype {
            relation: "implements".into(),
            ty: TypeRef::text(ty),
        }
    }

    #[test]
    fn identical_rust_snapshots_give_no_findings_from_any_rule() {
        let snap = sample();
        for rule in rules() {
            assert!(
                run(rule.id(), &snap, &snap).is_empty(),
                "{} fired on identical snapshots",
                rule.id()
            );
        }
    }

    #[test]
    fn a_trait_gaining_a_supertrait_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::Shape")
            .supertypes
            .push(extends("Clone"));
        let found = run("TRAIT_ADDED_SUPERTRAIT", &old, &new);
        assert_one(
            &found,
            "TRAIT_ADDED_SUPERTRAIT",
            "sample_api::Shape",
            Severity::Breaking,
        );
        assert_eq!(
            found[0].message,
            "public trait sample_api::Shape gained supertrait Clone"
        );
    }

    #[test]
    fn a_trait_gaining_a_sealing_supertrait_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::Shape")
            .supertypes
            .push(extends("crate_x::Sealed"));
        let found = run("TRAIT_NEWLY_SEALED", &old, &new);
        assert_one(
            &found,
            "TRAIT_NEWLY_SEALED",
            "sample_api::Shape",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_trait_losing_dyn_compatibility_is_breaking() {
        let mut old = sample();
        symbol_mut(&mut old, "sample_api::Shape")
            .ext
            .insert("dyn_compatible".into(), json!(true));
        let new = sample();
        let found = run("TRAIT_NO_LONGER_DYN_COMPATIBLE", &old, &new);
        assert_one(
            &found,
            "TRAIT_NO_LONGER_DYN_COMPATIBLE",
            "sample_api::Shape",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_required_method_added_to_a_trait_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::Shape::area",
            "sample_api::Shape::extra",
            "sample_api::Shape",
        );
        let found = run("TRAIT_METHOD_ADDED", &old, &new);
        assert_one(
            &found,
            "TRAIT_METHOD_ADDED",
            "sample_api::Shape",
            Severity::Breaking,
        );
        assert_eq!(
            found[0].message,
            "public trait sample_api::Shape gained required method extra"
        );
    }

    #[test]
    fn a_defaulted_method_added_to_a_trait_is_not_breaking() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::Shape::name",
            "sample_api::Shape::extra",
            "sample_api::Shape",
        );
        symbol_mut(&mut new, "sample_api::Shape::extra")
            .modifiers
            .push("default".into());
        assert!(run("TRAIT_METHOD_ADDED", &old, &new).is_empty());
    }

    #[test]
    fn an_associated_constant_without_default_added_to_a_trait_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::Shape::N",
            "sample_api::Shape::K",
            "sample_api::Shape",
        );
        symbol_mut(&mut new, "sample_api::Shape::K").value = None;
        let found = run("TRAIT_ASSOCIATED_CONST_ADDED", &old, &new);
        assert_one(
            &found,
            "TRAIT_ASSOCIATED_CONST_ADDED",
            "sample_api::Shape",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_variant_added_to_an_exhaustive_enum_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::Repr::X",
            "sample_api::Repr::Z",
            "sample_api::Repr",
        );
        let found = run("ENUM_VARIANT_ADDED", &old, &new);
        assert_one(
            &found,
            "ENUM_VARIANT_ADDED",
            "sample_api::Repr",
            Severity::Breaking,
        );
        assert_eq!(
            found[0].message,
            "public enum sample_api::Repr gained variant Z"
        );
    }

    #[test]
    fn a_variant_added_to_a_non_exhaustive_enum_is_not_breaking() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::shapes::Kind::A",
            "sample_api::shapes::Kind::Z",
            "sample_api::shapes::Kind",
        );
        assert!(run("ENUM_VARIANT_ADDED", &old, &new).is_empty());
    }

    #[test]
    fn marking_an_enum_non_exhaustive_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::Repr")
            .modifiers
            .push("non_exhaustive".into());
        let found = run("ENUM_MARKED_NON_EXHAUSTIVE", &old, &new);
        assert_one(
            &found,
            "ENUM_MARKED_NON_EXHAUSTIVE",
            "sample_api::Repr",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_function_becoming_unsafe_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::leaks")
            .modifiers
            .push("unsafe".into());
        let found = run("FUNCTION_UNSAFE_ADDED", &old, &new);
        assert_one(
            &found,
            "FUNCTION_UNSAFE_ADDED",
            "sample_api::leaks",
            Severity::Breaking,
        );
    }

    #[test]
    fn removing_an_extern_abi_from_a_function_is_breaking() {
        let mut old = sample();
        symbol_mut(&mut old, "sample_api::leaks")
            .modifiers
            .push("extern \"C\"".into());
        let new = sample();
        let found = run("FUNCTION_CHANGED_ABI", &old, &new);
        assert_one(
            &found,
            "FUNCTION_CHANGED_ABI",
            "sample_api::leaks",
            Severity::Breaking,
        );
        assert_eq!(
            found[0].message,
            "public function sample_api::leaks changed ABI: extern \"C\""
        );
    }

    #[test]
    fn a_struct_losing_a_derived_trait_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::shapes::Point")
            .supertypes
            .retain(|s| s.ty.text != "Clone");
        let found = run("DERIVE_TRAIT_IMPL_REMOVED", &old, &new);
        assert_one(
            &found,
            "DERIVE_TRAIT_IMPL_REMOVED",
            "sample_api::shapes::Point",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_struct_gaining_copy_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::shapes::Point")
            .supertypes
            .push(implements("Copy"));
        let found = run("COPY_IMPL_ADDED", &old, &new);
        assert_one(
            &found,
            "COPY_IMPL_ADDED",
            "sample_api::shapes::Point",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_new_exhaustive_struct_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::shapes::Point",
            "sample_api::shapes::Extra",
            "sample_api::shapes",
        );
        let found = run("EXHAUSTIVE_STRUCT_ADDED", &old, &new);
        assert_one(
            &found,
            "EXHAUSTIVE_STRUCT_ADDED",
            "sample_api::shapes::Extra",
            Severity::Review,
        );
    }

    #[test]
    fn a_new_struct_with_private_fields_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::shapes::Point",
            "sample_api::shapes::Extra",
            "sample_api::shapes",
        );
        symbol_mut(&mut new, "sample_api::shapes::Extra")
            .ext
            .insert("has_stripped_fields".into(), json!(true));
        assert!(run("EXHAUSTIVE_STRUCT_ADDED", &old, &new).is_empty());
        let found = run("EXHAUSTIVE_STRUCT_WITH_PRIVATE_FIELDS_ADDED", &old, &new);
        assert_one(
            &found,
            "EXHAUSTIVE_STRUCT_WITH_PRIVATE_FIELDS_ADDED",
            "sample_api::shapes::Extra",
            Severity::Review,
        );
    }

    #[test]
    fn a_new_exhaustive_enum_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::Repr",
            "sample_api::Fresh",
            "sample_api",
        );
        let found = run("EXHAUSTIVE_ENUM_ADDED", &old, &new);
        assert_one(
            &found,
            "EXHAUSTIVE_ENUM_ADDED",
            "sample_api::Fresh",
            Severity::Review,
        );
    }

    #[test]
    fn a_new_free_function_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        add_like(
            &mut new,
            "sample_api::generic",
            "sample_api::added_fn",
            "sample_api",
        );
        let found = run("FUNCTION_ADDED", &old, &new);
        assert_one(
            &found,
            "FUNCTION_ADDED",
            "sample_api::added_fn",
            Severity::Review,
        );
    }

    #[test]
    fn a_new_union_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        add_like(&mut new, "sample_api::U", "sample_api::V", "sample_api");
        let found = run("UNION_ADDED", &old, &new);
        assert_one(&found, "UNION_ADDED", "sample_api::V", Severity::Review);
    }

    #[test]
    fn a_newly_deprecated_type_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::shapes::Point").deprecated = deprecated();
        let found = run("TYPE_MARKED_DEPRECATED", &old, &new);
        assert_one(
            &found,
            "TYPE_MARKED_DEPRECATED",
            "sample_api::shapes::Point",
            Severity::Review,
        );
    }

    #[test]
    fn a_newly_deprecated_trait_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::Shape").deprecated = deprecated();
        let found = run("TRAIT_MARKED_DEPRECATED", &old, &new);
        assert_one(
            &found,
            "TRAIT_MARKED_DEPRECATED",
            "sample_api::Shape",
            Severity::Review,
        );
    }

    #[test]
    fn a_newly_deprecated_function_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::generic").deprecated = deprecated();
        let found = run("FUNCTION_MARKED_DEPRECATED", &old, &new);
        assert_one(
            &found,
            "FUNCTION_MARKED_DEPRECATED",
            "sample_api::generic",
            Severity::Review,
        );
    }

    #[test]
    fn a_newly_deprecated_variant_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::Repr::X").deprecated = deprecated();
        let found = run("ENUM_VARIANT_MARKED_DEPRECATED", &old, &new);
        assert_one(
            &found,
            "ENUM_VARIANT_MARKED_DEPRECATED",
            "sample_api::Repr::X",
            Severity::Review,
        );
    }

    #[test]
    fn dropping_non_exhaustive_from_an_enum_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::shapes::Kind")
            .modifiers
            .retain(|m| m != "non_exhaustive");
        let found = run("ENUM_NO_LONGER_NON_EXHAUSTIVE", &old, &new);
        assert_one(
            &found,
            "ENUM_NO_LONGER_NON_EXHAUSTIVE",
            "sample_api::shapes::Kind",
            Severity::Review,
        );
    }

    #[test]
    fn a_function_losing_unsafe_is_reported_for_review() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::shapes::Point::raw")
            .modifiers
            .retain(|m| m != "unsafe");
        let found = run("FUNCTION_NO_LONGER_UNSAFE", &old, &new);
        assert_one(
            &found,
            "FUNCTION_NO_LONGER_UNSAFE",
            "sample_api::shapes::Point::raw",
            Severity::Review,
        );
    }

    #[test]
    fn a_trait_losing_a_crate_supertrait_is_reported_for_review() {
        let mut old = sample();
        symbol_mut(&mut old, "sample_api::Shape")
            .supertypes
            .push(extends("crate_x::Sealed"));
        let new = sample();
        let found = run("UNCONDITIONALLY_SEALED_TRAIT_BECAME_UNSEALED", &old, &new);
        assert_one(
            &found,
            "UNCONDITIONALLY_SEALED_TRAIT_BECAME_UNSEALED",
            "sample_api::Shape",
            Severity::Review,
        );
    }

    #[test]
    fn a_non_public_function_changing_gives_no_findings() {
        let old = sample();
        let mut new = old.clone();
        let leaks = symbol_mut(&mut new, "sample_api::leaks");
        leaks.visibility = crate::model::Visibility::Private;
        leaks.modifiers.push("unsafe".into());
        assert!(run("FUNCTION_UNSAFE_ADDED", &old, &new).is_empty());
    }

    /// Sets the parameters and return type of a function or method, all positional.
    fn signature(snap: &mut Snapshot, id: &str, params: &[(&str, &str)], returns: Option<&str>) {
        symbol_mut(snap, id).signature = Some(crate::model::Signature {
            params: params
                .iter()
                .map(|(name, ty)| crate::model::Param {
                    name: name.to_string(),
                    kind: crate::model::ParamKind::Positional,
                    ty: Some(TypeRef::text(*ty)),
                    optional: false,
                    default: None,
                })
                .collect(),
            returns: returns.map(TypeRef::text),
            throws: vec![],
        });
    }

    #[test]
    fn a_struct_becoming_an_enum_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::shapes::Point").kind = crate::model::Kind::Enum;
        let found = run("TYPE_KIND_CHANGED", &old, &new);
        assert_one(
            &found,
            "TYPE_KIND_CHANGED",
            "sample_api::shapes::Point",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_public_function_made_crate_only_is_breaking() {
        let old = sample();
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::leaks").visibility = crate::model::Visibility::Internal;
        let found = run("VISIBILITY_NARROWED", &old, &new);
        assert_one(
            &found,
            "VISIBILITY_NARROWED",
            "sample_api::leaks",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_supertrait_removed_from_a_trait_is_breaking() {
        let mut old = sample();
        symbol_mut(&mut old, "sample_api::Shape")
            .supertypes
            .push(extends("Clone"));
        let new = sample();
        let found = run("SUPERTRAIT_REMOVED", &old, &new);
        assert_one(
            &found,
            "SUPERTRAIT_REMOVED",
            "sample_api::Shape",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_constant_changing_its_type_is_breaking() {
        let mut old = sample();
        symbol_mut(&mut old, "sample_api::MAX").ty = Some(TypeRef::text("u8"));
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::MAX").ty = Some(TypeRef::text("u16"));
        let found = run("TYPE_CHANGED", &old, &new);
        assert_one(
            &found,
            "TYPE_CHANGED",
            "sample_api::MAX",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_constant_changing_its_value_is_reported_for_review() {
        let mut old = sample();
        symbol_mut(&mut old, "sample_api::MAX").value = Some("1".into());
        let mut new = old.clone();
        symbol_mut(&mut new, "sample_api::MAX").value = Some("2".into());
        let found = run("CONSTANT_VALUE_CHANGED", &old, &new);
        assert_one(
            &found,
            "CONSTANT_VALUE_CHANGED",
            "sample_api::MAX",
            Severity::Review,
        );
    }

    #[test]
    fn a_parameter_removed_from_a_function_is_breaking() {
        let mut old = sample();
        signature(
            &mut old,
            "sample_api::leaks",
            &[("a", "u8"), ("b", "u8")],
            None,
        );
        let mut new = old.clone();
        signature(&mut new, "sample_api::leaks", &[("a", "u8")], None);
        let found = run("PARAMETER_REMOVED", &old, &new);
        assert_one(
            &found,
            "PARAMETER_REMOVED",
            "sample_api::leaks",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_parameter_added_to_a_function_is_breaking() {
        let mut old = sample();
        signature(&mut old, "sample_api::leaks", &[("a", "u8")], None);
        let mut new = old.clone();
        signature(
            &mut new,
            "sample_api::leaks",
            &[("a", "u8"), ("b", "u8")],
            None,
        );
        let found = run("PARAMETER_ADDED_REQUIRED", &old, &new);
        assert_one(
            &found,
            "PARAMETER_ADDED_REQUIRED",
            "sample_api::leaks",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_parameter_changing_its_type_is_breaking() {
        let mut old = sample();
        signature(&mut old, "sample_api::leaks", &[("a", "u8")], None);
        let mut new = old.clone();
        signature(&mut new, "sample_api::leaks", &[("a", "u16")], None);
        let found = run("PARAMETER_CHANGED_TYPE", &old, &new);
        assert_one(
            &found,
            "PARAMETER_CHANGED_TYPE",
            "sample_api::leaks",
            Severity::Breaking,
        );
    }

    #[test]
    fn a_return_type_changing_is_breaking() {
        let mut old = sample();
        signature(&mut old, "sample_api::leaks", &[], Some("u8"));
        let mut new = old.clone();
        signature(&mut new, "sample_api::leaks", &[], Some("u16"));
        let found = run("RETURN_CHANGED_TYPE", &old, &new);
        assert_one(
            &found,
            "RETURN_CHANGED_TYPE",
            "sample_api::leaks",
            Severity::Breaking,
        );
    }

    /// The detail lines of the query plan, for every query that reads one snapshot's symbols.
    fn plan_details(query: SelectStatement) -> String {
        let conn = Connection::open_in_memory().unwrap();
        crate::ir::schema::create(&conn).unwrap();
        let explain = ExplainStatement::new().statement(query).query_plan();
        let plan = explain.to_string(SqliteQueryBuilder);
        let mut stmt = conn.prepare(&plan).unwrap();
        let details: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        details.join(" | ")
    }

    #[test]
    fn the_rust_queries_read_one_snapshot_through_an_index() {
        for query in [modifier_query(1), attribute_query(1), relation_query(1)] {
            let plan = plan_details(query);
            assert!(!plan.contains("SCAN ir_symbol"), "full scan: {plan}");
            assert!(plan.contains("ir_symbol_snapshot"), "plan: {plan}");
        }
    }
}
