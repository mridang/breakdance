//! The TypeScript breakage rules over the IR, with ids and severity from `languages/typescript/rules/breaking.txt`. Members are matched by path, `parent.name` with a root
//! member written `.name`, not by qualified name: a TypeScript callable's qualified name carries its
//! parameter list, so a changed signature would otherwise look like a removed member. Findings are
//! unique per (path, detail), as the Cozo result sets were.

use crate::ir::rule::{Finding, Rule, Severity, SnapshotPair, render};
use crate::ir::schema::{self, SymbolRow};
use crate::ir::vocab::{Modifier, ParamKind, SymbolKind, Visibility};
use anyhow::Result;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

/// The consumer-facing group of a symbol kind, the same table the removed Cozo rules used. A change of group
/// is a change of what the name is. `None` for kinds with no group (events, macros, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    Namespace,
    Class,
    Interface,
    Enum,
    EnumCase,
    TypeAlias,
    Callable,
    Property,
    Value,
}

impl Group {
    fn as_str(self) -> &'static str {
        match self {
            Group::Namespace => "namespace",
            Group::Class => "class",
            Group::Interface => "interface",
            Group::Enum => "enum",
            Group::EnumCase => "enum_case",
            Group::TypeAlias => "type_alias",
            Group::Callable => "callable",
            Group::Property => "property",
            Group::Value => "value",
        }
    }

    /// Containers whose members are compared.
    fn is_container(self) -> bool {
        matches!(
            self,
            Group::Namespace | Group::Class | Group::Interface | Group::Enum
        )
    }
}

fn group_of(row: &SymbolRow) -> Option<Group> {
    Some(match row.kind {
        Some(SymbolKind::Package) => Group::Namespace,
        Some(SymbolKind::Class) => Group::Class,
        Some(SymbolKind::Interface) => Group::Interface,
        Some(SymbolKind::Enum) => Group::Enum,
        Some(SymbolKind::EnumMember) => Group::EnumCase,
        Some(SymbolKind::TypeAlias) => Group::TypeAlias,
        Some(SymbolKind::Function | SymbolKind::Method | SymbolKind::Constructor) => {
            Group::Callable
        }
        Some(SymbolKind::Property | SymbolKind::Field) => Group::Property,
        Some(SymbolKind::Variable | SymbolKind::Constant) => Group::Value,
        // TypeDoc's `other` has no normalised kind; the Cozo table files it under namespace.
        None if row.source_kind == "other" => Group::Namespace,
        _ => return None,
    })
}

/// `parent.name`, or `.name` for a root member, the key the Cozo rules used.
fn path_of(row: &SymbolRow) -> String {
    format!("{}.{}", row.parent_name.as_deref().unwrap_or(""), row.name)
}

/// The path as a reader sees it: `greet`, `Store.get`.
fn display(path: &str) -> String {
    path.strip_prefix('.').unwrap_or(path).to_string()
}

fn type_text(conn: &Connection, type_id: Option<i64>) -> Result<Option<String>> {
    type_id
        .map(|id| schema::type_row(conn, id).map(|t| t.text))
        .transpose()
}

/// The canonical name of a base: the target's name when the reference resolved, else its text.
fn base_name(conn: &Connection, type_id: i64) -> Result<String> {
    let row = schema::type_row(conn, type_id)?;
    Ok(row.target_name.unwrap_or(row.text))
}

/// One parameter, by position.
struct ParamFact {
    position: i64,
    name: String,
    variadic: bool,
    optional: bool,
    ty: Option<String>,
    /// The default value as source text, when the parameter has one.
    default: Option<String>,
}

/// One symbol of a snapshot with the facts the rules read about it.
struct Member {
    row: SymbolRow,
    path: String,
    group: Option<Group>,
    readonly: bool,
    is_static: bool,
    is_abstract: bool,
    /// Declared type text of a property or field.
    ty: Option<String>,
    /// The `optional` keyword. The normalised modifier vocabulary has no word for it, so the raw
    /// keyword is what identifies it.
    optional: bool,
    params: Vec<ParamFact>,
    returns: Option<String>,
    bases: Vec<String>,
}

impl Member {
    fn load(conn: &Connection, row: SymbolRow) -> Result<Member> {
        let modifiers = schema::modifiers_of(conn, row.id)?;
        let readonly = modifiers
            .iter()
            .any(|m| m.modifier == Some(Modifier::Readonly));
        let is_static = modifiers
            .iter()
            .any(|m| m.modifier == Some(Modifier::Static));
        let is_abstract = modifiers
            .iter()
            .any(|m| m.modifier == Some(Modifier::Abstract));
        let optional = modifiers.iter().any(|m| m.source_keyword == "optional");
        let ty = type_text(conn, row.type_id)?;
        let mut params = Vec::new();
        for p in schema::params_of(conn, row.id)? {
            params.push(ParamFact {
                position: p.position,
                name: p.name,
                variadic: p.param_kind == Some(ParamKind::VarPositional),
                optional: p.optional,
                ty: type_text(conn, p.type_id)?,
                default: p.default_text,
            });
        }
        let returns = match schema::signature_of(conn, row.id)? {
            Some(sig) => type_text(conn, sig.returns_type_id)?,
            None => None,
        };
        let mut bases = Vec::new();
        for relation in schema::relations_of(conn, row.id)? {
            bases.push(base_name(conn, relation.type_id)?);
        }
        Ok(Member {
            path: path_of(&row),
            group: group_of(&row),
            readonly,
            is_static,
            is_abstract,
            ty,
            optional,
            params,
            returns,
            bases,
            row,
        })
    }

    /// The kind word a message shows: the normalised kind, else the raw word.
    fn kind_word(&self) -> String {
        self.row
            .kind
            .map(|k| k.as_str().to_string())
            .unwrap_or_else(|| self.row.source_kind.clone())
    }
}

/// One snapshot loaded for the rules: every symbol, with indexes by id, path and qualified name.
struct Side {
    members: Vec<Member>,
    by_id: HashMap<i64, usize>,
    by_path: HashMap<String, Vec<usize>>,
    by_qualified: HashMap<String, Vec<usize>>,
}

impl Side {
    fn load(conn: &Connection, snapshot_id: i64) -> Result<Side> {
        let mut members = Vec::new();
        for row in schema::symbols_of(conn, snapshot_id)? {
            members.push(Member::load(conn, row)?);
        }
        let mut side = Side {
            members: Vec::new(),
            by_id: HashMap::new(),
            by_path: HashMap::new(),
            by_qualified: HashMap::new(),
        };
        for (index, member) in members.iter().enumerate() {
            side.by_id.insert(member.row.id, index);
            side.by_path
                .entry(member.path.clone())
                .or_default()
                .push(index);
            side.by_qualified
                .entry(member.row.qualified_name.clone())
                .or_default()
                .push(index);
        }
        side.members = members;
        Ok(side)
    }

    /// True when a container of this name exists here with a container group.
    fn is_container(&self, qualified: &str) -> bool {
        self.by_qualified.get(qualified).is_some_and(|ids| {
            ids.iter()
                .any(|&i| self.members[i].group.is_some_and(Group::is_container))
        })
    }

    /// Every ancestor of the symbol is public (the root has no ancestors).
    fn ancestors_public(&self, row: &SymbolRow) -> bool {
        match row.parent_id {
            Some(id) => self.by_id.get(&id).is_some_and(|&i| {
                let parent = &self.members[i].row;
                parent.visibility == Some(Visibility::Public) && self.ancestors_public(parent)
            }),
            None => row.parent_name.as_deref().unwrap_or("").is_empty(),
        }
    }

    /// The old side's `oldpub`: public members whose ancestors are public and whose container is a
    /// container on both sides (the root always is).
    fn public_members(&self, other: &Side) -> Vec<usize> {
        (0..self.members.len())
            .filter(|&i| {
                let row = &self.members[i].row;
                let parent = row.parent_name.as_deref().unwrap_or("");
                row.visibility == Some(Visibility::Public)
                    && self.ancestors_public(row)
                    && (parent.is_empty()
                        || (self.is_container(parent) && other.is_container(parent)))
            })
            .collect()
    }
}

/// Old public members (see `Side::public_members`) paired with every new member at the same path.
fn paired<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Member, &'a Member)> {
    old.public_members(new)
        .into_iter()
        .flat_map(|i| {
            let o = &old.members[i];
            new.by_path
                .get(&o.path)
                .into_iter()
                .flatten()
                .map(move |&j| (o, &new.members[j]))
        })
        .collect()
}

/// `paired` restricted to pairs where both sides have a group, as the Cozo `pair` relation was.
fn grouped<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Member, &'a Member, Group, Group)> {
    paired(old, new)
        .into_iter()
        .filter_map(|(o, n)| Some((o, n, o.group?, n.group?)))
        .collect()
}

/// What a search returns before it is rendered: the path, the detail, and where to point.
struct Hit {
    kind: String,
    symbol: String,
    detail: String,
    file: Option<String>,
    line: Option<i64>,
}

fn hit(member: &Member, detail: impl Into<String>) -> Hit {
    Hit {
        kind: member.kind_word(),
        symbol: display(&member.path),
        detail: detail.into(),
        file: member.row.file.clone(),
        line: member.row.line,
    }
}

/// Renders the hits as findings of one rule, dropping repeats of the same (symbol, detail).
fn findings(rule: &dyn Rule, hits: Vec<Hit>) -> Vec<Finding> {
    let mut seen = HashSet::new();
    hits.into_iter()
        .filter(|h| seen.insert((h.symbol.clone(), h.detail.clone())))
        .map(|h| Finding {
            rule: rule.id(),
            severity: rule.severity(),
            message: render(
                rule.message(),
                &[
                    ("kind", &h.kind),
                    ("symbol", &h.symbol),
                    ("detail", &h.detail),
                ],
            ),
            symbol: h.symbol,
            file: h.file,
            line: h.line,
        })
        .collect()
}

/// Declares a rule struct whose check is one search over the two loaded sides.
macro_rules! ts_rule {
    ($(#[$doc:meta])* $name:ident, $id:literal, $message:literal, $search:path) => {
        $(#[$doc])*
        pub struct $name;

        impl Rule for $name {
            fn id(&self) -> &'static str {
                $id
            }

            fn severity(&self) -> Severity {
                Severity::Breaking
            }

            fn message(&self) -> &'static str {
                $message
            }

            fn check(&self, conn: &Connection, pair: SnapshotPair) -> Result<Vec<Finding>> {
                let old = Side::load(conn, pair.old)?;
                let new = Side::load(conn, pair.new)?;
                Ok(findings(self, $search(&old, &new)))
            }
        }
    };
}

/// OBJECT_REMOVED: a public old member has no member at its path in the new snapshot.
fn removed(old: &Side, new: &Side) -> Vec<Hit> {
    old.public_members(new)
        .into_iter()
        .map(|i| &old.members[i])
        .filter(|m| !new.by_path.contains_key(&m.path))
        .map(|m| hit(m, ""))
        .collect()
}

/// OBJECT_CHANGED_KIND: the same path changes group, so `new C()` or `obj.m` stops compiling.
fn changed_kind(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, gn)| go != gn)
        .map(|(_, n, go, gn)| hit(n, format!("{} -> {}", go.as_str(), gn.as_str())))
        .collect()
}

/// OBJECT_VISIBILITY_NARROWED: a public member is protected, private or otherwise not public now.
fn visibility_narrowed(old: &Side, new: &Side) -> Vec<Hit> {
    paired(old, new)
        .into_iter()
        .filter(|(_, n)| n.row.visibility != Some(Visibility::Public))
        .map(|(_, n)| hit(n, format!("public -> {}", n.row.source_visibility)))
        .collect()
}

/// CLASS_REMOVED_BASE: a class or interface no longer extends or implements a base it had.
fn removed_base(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, _)| matches!(go, Group::Class | Group::Interface))
        .flat_map(|(o, n, _, _)| {
            o.bases
                .iter()
                .filter(|base| !n.bases.contains(base))
                .map(|base| hit(n, base.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// PARAMETER_REMOVED: a position the old signature had is gone, so calls passing it fail.
fn parameter_removed(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .flat_map(|(o, n)| {
            o.params
                .iter()
                .filter(|p| !n.params.iter().any(|q| q.position == p.position))
                .map(|p| hit(n, p.name.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// PARAMETER_ADDED_REQUIRED: a new required position that is not a rest parameter.
fn parameter_added_required(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .flat_map(|(o, n)| {
            n.params
                .iter()
                .filter(|q| !q.optional && !q.variadic)
                .filter(|q| !o.params.iter().any(|p| p.position == q.position))
                .map(|q| hit(n, q.name.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// PARAMETER_CHANGED_REQUIRED: an optional parameter at a position becomes required.
fn parameter_changed_required(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .flat_map(|(o, n)| {
            o.params
                .iter()
                .filter(|p| p.optional)
                .flat_map(|p| {
                    n.params
                        .iter()
                        .filter(move |q| q.position == p.position && !q.optional)
                        .map(|q| hit(n, q.name.clone()))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// PARAMETER_CHANGED_TYPE: the declared type text at the same position differs. A widening (the old
/// type is assignable to the new one) breaks no caller, so it is not reported.
fn parameter_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .flat_map(|(o, n)| {
            o.params
                .iter()
                .flat_map(|p| {
                    n.params
                        .iter()
                        .filter(move |q| {
                            q.position == p.position
                                && q.ty != p.ty
                                && !widens(p.ty.as_deref(), q.ty.as_deref())
                        })
                        .map(|q| {
                            hit(
                                n,
                                format!(
                                    "{}: {} -> {}",
                                    p.name,
                                    p.ty.as_deref().unwrap_or(""),
                                    q.ty.as_deref().unwrap_or("")
                                ),
                            )
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// RETURN_CHANGED_TYPE: the declared return type text differs; both sides must declare one. A
/// narrowing (the new type is assignable to the old one) breaks no caller, so it is not reported.
fn return_changed_type(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .filter_map(|(o, n)| match (&o.returns, &n.returns) {
            (Some(a), Some(b)) if a != b && !assignable(b, a) => {
                Some(hit(n, format!("{a} -> {b}")))
            }
            _ => None,
        })
        .collect()
}

/// True when a parameter typed `old` accepts every value of type `new`, so the change is a widening.
fn widens(old: Option<&str>, new: Option<&str>) -> bool {
    match (old, new) {
        (Some(a), Some(b)) => assignable(a, b),
        _ => false,
    }
}

/// A conservative assignability check over declared type text: equal text, a literal or a union
/// whose members all fit, or a union with a member accepting the source. Anything else is not
/// assignable, so the caller keeps the finding.
fn assignable(src: &str, dst: &str) -> bool {
    let (src, dst) = (src.trim(), dst.trim());
    if src == dst || dst == "any" || dst == "unknown" {
        return true;
    }
    let src_members = split_union(src);
    if src_members.len() > 1 {
        return src_members.iter().all(|m| assignable(m, dst));
    }
    let dst_members = split_union(dst);
    if dst_members.len() > 1 {
        return dst_members.iter().any(|m| assignable(src, m));
    }
    literal_base(src).is_some_and(|base| base == dst)
}

/// The primitive a literal type widens to: a string, number or boolean literal.
fn literal_base(text: &str) -> Option<&'static str> {
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        Some("string")
    } else if text == "true" || text == "false" {
        Some("boolean")
    } else if text.parse::<f64>().is_ok() {
        Some("number")
    } else {
        None
    }
}

/// Splits a type text on its top-level `|`, leaving nested generics, tuples and object types whole.
fn split_union(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let mut in_string = false;
    for (i, c) in text.char_indices() {
        match c {
            '"' => in_string = !in_string,
            _ if in_string => {}
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            '|' if depth == 0 => {
                parts.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts
}

/// READONLY_ADDED: an existing property gains `readonly`, so assignments to it stop compiling.
fn readonly_added(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, go, gn)| {
            *go == Group::Property && *gn == Group::Property && n.readonly && !o.readonly
        })
        .map(|(_, n, _, _)| hit(n, "readonly"))
        .collect()
}

/// PROPERTY_OPTIONAL_TO_REQUIRED: an optional interface member becomes required.
fn optional_to_required(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, _, _)| o.optional && !n.optional)
        .filter(|(_, n, _, _)| {
            let parent = n.row.parent_name.as_deref().unwrap_or("");
            new.by_qualified.get(parent).is_some_and(|ids| {
                ids.iter()
                    .any(|&i| new.members[i].group == Some(Group::Interface))
            })
        })
        .map(|(_, n, _, _)| hit(n, "optional -> required"))
        .collect()
}

/// True when a container of this name is an interface on that side.
fn is_interface(side: &Side, qualified: &str) -> bool {
    side.by_qualified.get(qualified).is_some_and(|ids| {
        ids.iter()
            .any(|&i| side.members[i].group == Some(Group::Interface))
    })
}

/// Callables and properties: the members a `static` keyword can change.
fn is_member_group(group: Group) -> bool {
    matches!(group, Group::Callable | Group::Property)
}

/// CLASS_BECAME_ABSTRACT: a class gains `abstract`, so `new` on it stops compiling.
fn class_became_abstract(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, go, gn)| {
            *go == Group::Class && *gn == Group::Class && n.is_abstract && !o.is_abstract
        })
        .map(|(_, n, _, _)| hit(n, ""))
        .collect()
}

/// METHOD_BECAME_ABSTRACT: a method gains `abstract`, so subclasses must now implement it.
fn method_became_abstract(old: &Side, new: &Side) -> Vec<Hit> {
    callable_pairs(old, new)
        .into_iter()
        .filter(|(o, n)| n.row.kind == Some(SymbolKind::Method) && n.is_abstract && !o.is_abstract)
        .map(|(_, n)| hit(n, ""))
        .collect()
}

/// MEMBER_BECAME_STATIC: an instance member gains `static`, so `obj.m` stops compiling.
fn member_became_static(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, go, gn)| {
            is_member_group(*go) && is_member_group(*gn) && n.is_static && !o.is_static
        })
        .map(|(_, n, _, _)| hit(n, ""))
        .collect()
}

/// MEMBER_BECAME_INSTANCE: a static member loses `static`, so `C.m` stops compiling.
fn member_became_instance(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(o, n, go, gn)| {
            is_member_group(*go) && is_member_group(*gn) && o.is_static && !n.is_static
        })
        .map(|(_, n, _, _)| hit(n, ""))
        .collect()
}

/// INTERFACE_MEMBER_ADDED: a new required member on an interface that exists on both sides, so
/// every type implementing the interface must add it.
fn interface_member_added(old: &Side, new: &Side) -> Vec<Hit> {
    new.members
        .iter()
        .filter(|m| {
            let parent = m.row.parent_name.as_deref().unwrap_or("");
            m.row.visibility == Some(Visibility::Public)
                && !m.optional
                && !old.by_path.contains_key(&m.path)
                && is_interface(old, parent)
                && is_interface(new, parent)
        })
        .map(|m| hit(m, ""))
        .collect()
}

/// CONSTANT_VALUE_CHANGED: the value of a constant or variable with a value changed.
fn constant_value_changed(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, gn)| *go == Group::Value && *gn == Group::Value)
        .filter_map(|(o, n, _, _)| match (&o.row.value, &n.row.value) {
            (Some(a), Some(b)) if a != b => Some(hit(n, format!("{a} -> {b}"))),
            _ => None,
        })
        .collect()
}

/// PARAMETER_CHANGED_DEFAULT: a parameter at the same position has another default value.
fn parameter_changed_default(old: &Side, new: &Side) -> Vec<Hit> {
    let mut out = Vec::new();
    for (o, n) in callable_pairs(old, new) {
        for p in &o.params {
            for q in n.params.iter().filter(|q| q.position == p.position) {
                if let (Some(a), Some(b)) = (&p.default, &q.default)
                    && a != b
                {
                    out.push(hit(n, format!("{}: {a} -> {b}", p.name)));
                }
            }
        }
    }
    out
}

/// PARAMETER_CHANGED_KIND: a parameter at the same position changed between a rest and a fixed one.
fn parameter_changed_kind(old: &Side, new: &Side) -> Vec<Hit> {
    let mut out = Vec::new();
    for (o, n) in callable_pairs(old, new) {
        for p in &o.params {
            for q in n.params.iter().filter(|q| q.position == p.position) {
                if p.variadic != q.variadic {
                    out.push(hit(n, q.name.clone()));
                }
            }
        }
    }
    out
}

/// PROPERTY_TYPE_CHANGED: a property's declared type text differs; both sides must declare one.
fn property_type_changed(old: &Side, new: &Side) -> Vec<Hit> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, gn)| *go == Group::Property && *gn == Group::Property)
        .filter_map(|(o, n, _, _)| match (&o.ty, &n.ty) {
            (Some(a), Some(b)) if a != b => Some(hit(n, format!("{a} -> {b}"))),
            _ => None,
        })
        .collect()
}

/// Pairs of callables (both sides in the callable group).
fn callable_pairs<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Member, &'a Member)> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, gn)| *go == Group::Callable && *gn == Group::Callable)
        .map(|(o, n, _, _)| (o, n))
        .collect()
}

ts_rule!(
    /// OBJECT_REMOVED for TypeScript: matched by path, so a changed signature is not a removal.
    ObjectRemoved,
    "OBJECT_REMOVED",
    "public {kind} {symbol} was removed",
    removed
);

ts_rule!(
    /// OBJECT_CHANGED_KIND: the same path changes group (class to interface, method to property).
    ObjectChangedKind,
    "OBJECT_CHANGED_KIND",
    "{symbol} changed from {detail}",
    changed_kind
);

ts_rule!(
    /// OBJECT_VISIBILITY_NARROWED: a public member becomes protected or private.
    ObjectVisibilityNarrowed,
    "OBJECT_VISIBILITY_NARROWED",
    "{kind} {symbol} narrowed from {detail}",
    visibility_narrowed
);

ts_rule!(
    /// CLASS_REMOVED_BASE: a class or interface stops extending or implementing a type.
    ClassRemovedBase,
    "CLASS_REMOVED_BASE",
    "{symbol} no longer extends or implements {detail}",
    removed_base
);

ts_rule!(
    /// PARAMETER_REMOVED: a parameter position is gone.
    ParameterRemoved,
    "PARAMETER_REMOVED",
    "{symbol} parameter {detail} was removed",
    parameter_removed
);

ts_rule!(
    /// PARAMETER_ADDED_REQUIRED: a new required parameter.
    ParameterAddedRequired,
    "PARAMETER_ADDED_REQUIRED",
    "{symbol} gained required parameter {detail}",
    parameter_added_required
);

ts_rule!(
    /// PARAMETER_CHANGED_REQUIRED: an optional parameter became required.
    ParameterChangedRequired,
    "PARAMETER_CHANGED_REQUIRED",
    "{symbol} parameter {detail} became required",
    parameter_changed_required
);

ts_rule!(
    /// PARAMETER_CHANGED_TYPE: a parameter's declared type text changed.
    ParameterChangedType,
    "PARAMETER_CHANGED_TYPE",
    "{symbol} parameter type changed: {detail}",
    parameter_changed_type
);

ts_rule!(
    /// RETURN_CHANGED_TYPE: a return type's declared text changed.
    ReturnChangedType,
    "RETURN_CHANGED_TYPE",
    "{symbol} return type changed: {detail}",
    return_changed_type
);

ts_rule!(
    /// READONLY_ADDED: an existing property gains `readonly`.
    ReadonlyAdded,
    "READONLY_ADDED",
    "{symbol} became readonly",
    readonly_added
);

ts_rule!(
    /// CLASS_BECAME_ABSTRACT: a class gains `abstract`.
    ClassBecameAbstract,
    "CLASS_BECAME_ABSTRACT",
    "{symbol} became abstract",
    class_became_abstract
);

ts_rule!(
    /// METHOD_BECAME_ABSTRACT: a method gains `abstract`.
    MethodBecameAbstract,
    "METHOD_BECAME_ABSTRACT",
    "{symbol} became abstract",
    method_became_abstract
);

ts_rule!(
    /// MEMBER_BECAME_STATIC: an instance member gains `static`.
    MemberBecameStatic,
    "MEMBER_BECAME_STATIC",
    "{symbol} became static",
    member_became_static
);

ts_rule!(
    /// MEMBER_BECAME_INSTANCE: a static member loses `static`.
    MemberBecameInstance,
    "MEMBER_BECAME_INSTANCE",
    "{symbol} became an instance member",
    member_became_instance
);

ts_rule!(
    /// INTERFACE_MEMBER_ADDED: a required member is added to an existing interface.
    InterfaceMemberAdded,
    "INTERFACE_MEMBER_ADDED",
    "{symbol} was added as a required interface member",
    interface_member_added
);

ts_rule!(
    /// CONSTANT_VALUE_CHANGED: a constant or variable with a value has another value.
    ConstantValueChanged,
    "CONSTANT_VALUE_CHANGED",
    "{symbol} value changed: {detail}",
    constant_value_changed
);

ts_rule!(
    /// PARAMETER_CHANGED_DEFAULT: a parameter's default value changed.
    ParameterChangedDefault,
    "PARAMETER_CHANGED_DEFAULT",
    "{symbol} parameter default changed: {detail}",
    parameter_changed_default
);

ts_rule!(
    /// PARAMETER_CHANGED_KIND: a parameter changed between a rest and a fixed parameter.
    ParameterChangedKind,
    "PARAMETER_CHANGED_KIND",
    "{symbol} parameter {detail} changed kind",
    parameter_changed_kind
);

ts_rule!(
    /// PROPERTY_TYPE_CHANGED: a property's declared type changed.
    PropertyTypeChanged,
    "PROPERTY_TYPE_CHANGED",
    "{symbol} property type changed: {detail}",
    property_type_changed
);

ts_rule!(
    /// PROPERTY_OPTIONAL_TO_REQUIRED: an optional interface member became required.
    PropertyOptionalToRequired,
    "PROPERTY_OPTIONAL_TO_REQUIRED",
    "{symbol} became required",
    optional_to_required
);

/// The TypeScript rules, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ObjectRemoved),
        Box::new(ObjectChangedKind),
        Box::new(ObjectVisibilityNarrowed),
        Box::new(ClassRemovedBase),
        Box::new(ParameterRemoved),
        Box::new(ParameterAddedRequired),
        Box::new(ParameterChangedRequired),
        Box::new(ParameterChangedType),
        Box::new(ReturnChangedType),
        Box::new(ReadonlyAdded),
        Box::new(PropertyOptionalToRequired),
        Box::new(ClassBecameAbstract),
        Box::new(MethodBecameAbstract),
        Box::new(MemberBecameStatic),
        Box::new(MemberBecameInstance),
        Box::new(InterfaceMemberAdded),
        Box::new(ConstantValueChanged),
        Box::new(ParameterChangedDefault),
        Box::new(ParameterChangedKind),
        Box::new(PropertyTypeChanged),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::load::load;
    use crate::model::{
        Kind, Param, ParamKind as ModelParamKind, Signature, Snapshot, SourceInfo, Supertype,
        Symbol, TypeRef, Visibility as ModelVisibility,
    };

    fn snapshot(symbols: Vec<Symbol>) -> Snapshot {
        Snapshot {
            schema_version: crate::model::SCHEMA_VERSION,
            language: "typescript".into(),
            package: "demo".into(),
            source: SourceInfo {
                tool: "typedoc".into(),
                tool_version: None,
                format_version: None,
            },
            symbols,
            unresolved: vec![],
        }
    }

    /// A top-level or nested member. TypeScript members of a container are `Parent.name`.
    fn member(parent: Option<&str>, name: &str, kind: Kind) -> Symbol {
        let id = match parent {
            Some(p) => format!("{p}.{name}"),
            None => name.to_string(),
        };
        let mut s = Symbol::new(id, kind, name);
        s.parent = parent.map(String::from);
        s.visibility = ModelVisibility::Public;
        s
    }

    fn class(name: &str) -> Symbol {
        member(None, name, Kind::Class)
    }

    /// A callable whose id carries its parameter list, as the TypeScript adapter writes it.
    fn callable(
        parent: Option<&str>,
        name: &str,
        params: &[(&str, &str, bool)],
        returns: Option<&str>,
    ) -> Symbol {
        let kind = if parent.is_some() {
            Kind::Method
        } else {
            Kind::Function
        };
        let mut s = member(parent, name, kind);
        let keys: Vec<&str> = params.iter().map(|(_, ty, _)| *ty).collect();
        s.id = format!("{}({})", s.id, keys.join(","));
        s.signature = Some(Signature {
            params: params
                .iter()
                .map(|(n, ty, optional)| Param {
                    name: n.to_string(),
                    kind: ModelParamKind::Positional,
                    ty: Some(TypeRef::text(*ty)),
                    optional: *optional,
                    default: None,
                })
                .collect(),
            returns: returns.map(TypeRef::text),
            throws: vec![],
        });
        s
    }

    fn property(parent: &str, name: &str, optional: bool, readonly: bool) -> Symbol {
        let mut s = member(Some(parent), name, Kind::Property);
        if optional {
            s.modifiers.push("optional".into());
        }
        if readonly {
            s.modifiers.push("readonly".into());
        }
        s
    }

    fn run(rule: &dyn Rule, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
        let mut conn = Connection::open_in_memory().unwrap();
        let old_id = load(&mut conn, old).unwrap();
        let new_id = load(&mut conn, new).unwrap();
        rule.check(
            &conn,
            SnapshotPair {
                old: old_id,
                new: new_id,
            },
        )
        .unwrap()
    }

    fn row(kind: SymbolKind) -> SymbolRow {
        SymbolRow {
            id: 1,
            snapshot_id: 1,
            kind: Some(kind),
            source_kind: format!("{kind:?}").to_lowercase(),
            visibility: Some(Visibility::Public),
            source_visibility: "public".into(),
            visibility_basis: None,
            parent_id: None,
            parent_name: None,
            name: "x".into(),
            qualified_name: "x".into(),
            file: None,
            line: None,
            type_id: None,
            value: None,
            docs: None,
            internal: false,
            deprecated: false,
            deprecation_message: None,
            deprecation_since: None,
            deprecation_for_removal: false,
        }
    }

    #[test]
    fn group_table_matches_the_cozo_kinds() {
        assert_eq!(group_of(&row(SymbolKind::Method)), Some(Group::Callable));
        assert_eq!(
            group_of(&row(SymbolKind::Constructor)),
            Some(Group::Callable)
        );
        assert_eq!(group_of(&row(SymbolKind::Field)), Some(Group::Property));
        assert_eq!(
            group_of(&row(SymbolKind::EnumMember)),
            Some(Group::EnumCase)
        );
        assert_eq!(group_of(&row(SymbolKind::Event)), None);
        let mut other = row(SymbolKind::Method);
        other.kind = None;
        other.source_kind = "other".into();
        assert_eq!(group_of(&other), Some(Group::Namespace));
    }

    #[test]
    fn object_removed_reports_a_removed_public_function() {
        let old = snapshot(vec![
            callable(None, "greet", &[("name", "string", false)], Some("string")),
            callable(None, "keep", &[], None),
        ]);
        let new = snapshot(vec![callable(None, "keep", &[], None)]);
        let findings = run(&ObjectRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, "OBJECT_REMOVED");
        assert_eq!(findings[0].severity, Severity::Breaking);
        assert_eq!(findings[0].symbol, "greet");
        assert_eq!(findings[0].message, "public Function greet was removed");
    }

    #[test]
    fn object_removed_ignores_a_changed_signature_at_the_same_path() {
        let old = snapshot(vec![callable(
            None,
            "send",
            &[("payload", "string", false)],
            None,
        )]);
        let new = snapshot(vec![callable(
            None,
            "send",
            &[("payload", "number", false)],
            None,
        )]);
        assert!(run(&ObjectRemoved, &old, &new).is_empty());
    }

    #[test]
    fn object_removed_ignores_a_removed_private_member() {
        let mut private = member(Some("Store"), "get", Kind::Method);
        private.visibility = ModelVisibility::Private;
        let old = snapshot(vec![class("Store"), private]);
        let new = snapshot(vec![class("Store")]);
        assert!(run(&ObjectRemoved, &old, &new).is_empty());
    }

    #[test]
    fn a_removed_container_reports_only_itself() {
        let old = snapshot(vec![
            class("Store"),
            member(Some("Store"), "get", Kind::Method),
        ]);
        let new = snapshot(vec![]);
        let findings = run(&ObjectRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "Store");
    }

    #[test]
    fn object_changed_kind_reports_a_class_that_became_an_interface() {
        let old = snapshot(vec![class("Service")]);
        let new = snapshot(vec![member(None, "Service", Kind::Interface)]);
        let findings = run(&ObjectChangedKind, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "Service");
        assert_eq!(
            findings[0].message,
            "Service changed from class -> interface"
        );
        assert!(run(&ObjectRemoved, &old, &new).is_empty());
    }

    #[test]
    fn visibility_narrowed_reports_a_public_member_made_private() {
        let mut private = member(Some("Store"), "get", Kind::Method);
        private.visibility = ModelVisibility::Private;
        let old = snapshot(vec![
            class("Store"),
            member(Some("Store"), "get", Kind::Method),
        ]);
        let new = snapshot(vec![class("Store"), private]);
        let findings = run(&ObjectVisibilityNarrowed, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "Store.get");
        assert_eq!(
            findings[0].message,
            "Method Store.get narrowed from public -> private"
        );
    }

    #[test]
    fn class_removed_base_reports_a_dropped_extends() {
        let mut child = class("Child");
        child.supertypes = vec![Supertype {
            relation: "extends".into(),
            ty: TypeRef::text("Base"),
        }];
        let old = snapshot(vec![class("Base"), child]);
        let new = snapshot(vec![class("Base"), class("Child")]);
        let findings = run(&ClassRemovedBase, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "Child");
        assert_eq!(
            findings[0].message,
            "Child no longer extends or implements Base"
        );
    }

    fn client(send: Symbol) -> Snapshot {
        snapshot(vec![class("Client"), send])
    }

    #[test]
    fn parameter_removed_reports_the_dropped_position() {
        let old = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false), ("retries", "number", false)],
            None,
        ));
        let new = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false)],
            None,
        ));
        let findings = run(&ParameterRemoved, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "Client.send");
        assert_eq!(
            findings[0].message,
            "Client.send parameter retries was removed"
        );
    }

    #[test]
    fn parameter_added_required_reports_a_new_required_position() {
        let old = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false)],
            None,
        ));
        let new = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false), ("retries", "number", false)],
            None,
        ));
        let findings = run(&ParameterAddedRequired, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "Client.send gained required parameter retries"
        );
    }

    #[test]
    fn parameter_added_optional_gives_no_finding() {
        let old = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false)],
            None,
        ));
        let new = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false), ("retries", "number", true)],
            None,
        ));
        assert!(run(&ParameterAddedRequired, &old, &new).is_empty());
    }

    #[test]
    fn parameter_changed_required_reports_an_optional_one_made_required() {
        let old = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false), ("retries", "number", true)],
            None,
        ));
        let new = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false), ("retries", "number", false)],
            None,
        ));
        let findings = run(&ParameterChangedRequired, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "Client.send parameter retries became required"
        );
    }

    #[test]
    fn parameter_changed_type_reports_the_old_and_new_text() {
        let old = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false)],
            None,
        ));
        let new = client(callable(
            Some("Client"),
            "send",
            &[("payload", "number", false)],
            None,
        ));
        let findings = run(&ParameterChangedType, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "Client.send parameter type changed: payload: string -> number"
        );
    }

    #[test]
    fn return_changed_type_reports_the_old_and_new_text() {
        let old = snapshot(vec![
            class("Box"),
            callable(Some("Box"), "size", &[], Some("string")),
        ]);
        let new = snapshot(vec![
            class("Box"),
            callable(Some("Box"), "size", &[], Some("number")),
        ]);
        let findings = run(&ReturnChangedType, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "Box.size return type changed: string -> number"
        );
    }

    #[test]
    fn parameter_changed_type_ignores_a_widening() {
        let old = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string", false)],
            None,
        ));
        let new = client(callable(
            Some("Client"),
            "send",
            &[("payload", "string | number", false)],
            None,
        ));
        assert!(run(&ParameterChangedType, &old, &new).is_empty());
    }

    #[test]
    fn return_changed_type_ignores_a_narrowing_to_literals() {
        let old = snapshot(vec![
            class("Box"),
            callable(Some("Box"), "kind", &[], Some("string")),
        ]);
        let new = snapshot(vec![
            class("Box"),
            callable(Some("Box"), "kind", &[], Some("\"a\" | \"b\"")),
        ]);
        assert!(run(&ReturnChangedType, &old, &new).is_empty());
    }

    #[test]
    fn assignable_accepts_literal_unions_and_rejects_unrelated_types() {
        assert!(assignable("\"a\" | \"b\"", "string"));
        assert!(assignable("string", "string | number"));
        assert!(assignable("1", "number"));
        assert!(!assignable("string", "number"));
        assert!(!assignable("string | number", "string"));
        assert!(!assignable("Map<string, number>", "Map<string, string>"));
    }

    #[test]
    fn readonly_added_reports_a_property_that_gains_readonly() {
        let old = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
        let new = snapshot(vec![class("Point"), property("Point", "x", false, true)]);
        let findings = run(&ReadonlyAdded, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "Point.x");
        assert_eq!(findings[0].message, "Point.x became readonly");
    }

    #[test]
    fn optional_to_required_reports_an_interface_member_made_required() {
        let opts = || member(None, "Opts", Kind::Interface);
        let old = snapshot(vec![opts(), property("Opts", "timeout", true, false)]);
        let new = snapshot(vec![opts(), property("Opts", "timeout", false, false)]);
        let findings = run(&PropertyOptionalToRequired, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "Opts.timeout");
        assert_eq!(findings[0].message, "Opts.timeout became required");
    }

    #[test]
    fn optional_to_required_ignores_a_class_property() {
        let old = snapshot(vec![
            class("Opts"),
            property("Opts", "timeout", true, false),
        ]);
        let new = snapshot(vec![
            class("Opts"),
            property("Opts", "timeout", false, false),
        ]);
        assert!(run(&PropertyOptionalToRequired, &old, &new).is_empty());
    }

    /// A callable whose first parameter has the given default value.
    fn with_default(mut s: Symbol, default: &str) -> Symbol {
        s.signature.as_mut().unwrap().params[0].default = Some(default.into());
        s
    }

    #[test]
    fn class_became_abstract_reports_the_class() {
        let old = snapshot(vec![class("Base")]);
        let mut base = class("Base");
        base.modifiers.push("abstract".into());
        let findings = run(&ClassBecameAbstract, &old, &snapshot(vec![base]));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "Base became abstract");
    }

    #[test]
    fn method_became_abstract_reports_the_method() {
        let old = client(callable(Some("Client"), "send", &[], None));
        let mut send = callable(Some("Client"), "send", &[], None);
        send.modifiers.push("abstract".into());
        let findings = run(&MethodBecameAbstract, &old, &client(send));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "Client.send became abstract");
    }

    #[test]
    fn member_became_static_reports_the_property() {
        let old = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
        let mut x = property("Point", "x", false, false);
        x.modifiers.push("static".into());
        let findings = run(
            &MemberBecameStatic,
            &old,
            &snapshot(vec![class("Point"), x]),
        );
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "Point.x became static");
    }

    #[test]
    fn member_became_instance_reports_the_static_member_that_lost_static() {
        let mut x = property("Point", "x", false, false);
        x.modifiers.push("static".into());
        let old = snapshot(vec![class("Point"), x]);
        let new = snapshot(vec![class("Point"), property("Point", "x", false, false)]);
        let findings = run(&MemberBecameInstance, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "Point.x became an instance member");
    }

    #[test]
    fn interface_member_added_reports_a_new_required_member() {
        let opts = || member(None, "Opts", Kind::Interface);
        let old = snapshot(vec![opts()]);
        let new = snapshot(vec![opts(), property("Opts", "timeout", false, false)]);
        let findings = run(&InterfaceMemberAdded, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].symbol, "Opts.timeout");
    }

    #[test]
    fn interface_member_added_ignores_an_optional_member() {
        let opts = || member(None, "Opts", Kind::Interface);
        let old = snapshot(vec![opts()]);
        let new = snapshot(vec![opts(), property("Opts", "timeout", true, false)]);
        assert!(run(&InterfaceMemberAdded, &old, &new).is_empty());
    }

    #[test]
    fn constant_value_changed_reports_the_old_and_new_value() {
        let mut before = member(None, "LIMIT", Kind::Constant);
        before.value = Some("10".into());
        let mut after = member(None, "LIMIT", Kind::Constant);
        after.value = Some("20".into());
        let findings = run(
            &ConstantValueChanged,
            &snapshot(vec![before]),
            &snapshot(vec![after]),
        );
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].message, "LIMIT value changed: 10 -> 20");
    }

    #[test]
    fn parameter_changed_default_reports_the_old_and_new_default() {
        let call = |default: &str| {
            client(with_default(
                callable(Some("Client"), "send", &[("retries", "number", true)], None),
                default,
            ))
        };
        let findings = run(&ParameterChangedDefault, &call("1"), &call("2"));
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "Client.send parameter default changed: retries: 1 -> 2"
        );
    }

    #[test]
    fn parameter_changed_kind_reports_a_fixed_parameter_made_rest() {
        let old = client(callable(
            Some("Client"),
            "send",
            &[("items", "string", false)],
            None,
        ));
        let mut rest = callable(Some("Client"), "send", &[("items", "string", false)], None);
        rest.signature.as_mut().unwrap().params[0].kind = ModelParamKind::Variadic;
        let findings = run(&ParameterChangedKind, &old, &client(rest));
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "Client.send parameter items changed kind"
        );
    }

    #[test]
    fn property_type_changed_reports_the_old_and_new_type() {
        let mut before = property("Point", "x", false, false);
        before.ty = Some(TypeRef::text("number"));
        let mut after = property("Point", "x", false, false);
        after.ty = Some(TypeRef::text("string"));
        let old = snapshot(vec![class("Point"), before]);
        let new = snapshot(vec![class("Point"), after]);
        let findings = run(&PropertyTypeChanged, &old, &new);
        assert_eq!(findings.len(), 1);
        assert_eq!(
            findings[0].message,
            "Point.x property type changed: number -> string"
        );
    }

    #[test]
    fn identical_snapshots_give_no_findings_from_any_rule() {
        let snap = snapshot(vec![
            class("Store"),
            member(Some("Store"), "get", Kind::Method),
            callable(
                Some("Store"),
                "put",
                &[("key", "string", false)],
                Some("void"),
            ),
        ]);
        for rule in rules() {
            assert!(run(rule.as_ref(), &snap, &snap).is_empty(), "{}", rule.id());
        }
    }

    #[test]
    fn every_rule_is_a_breaking_rule_with_a_unique_id() {
        let rules = rules();
        let ids: HashSet<&str> = rules.iter().map(|r| r.id()).collect();
        assert_eq!(ids.len(), rules.len());
        assert!(rules.iter().all(|r| r.severity() == Severity::Breaking));
    }
}
