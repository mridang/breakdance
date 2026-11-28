//! The Python breakage rules: Griffe's breakage kinds (`griffe/_internal/diff.py`) read from the
//! IR. Each rule keeps the id, severity and breaking set of `languages/python/rules/breaking.txt`.
//! The two attribute kinds of the Cozo rules (ATTRIBUTE_CHANGED_TYPE, ATTRIBUTE_CHANGED_VALUE)
//! are not here: Griffe never yields them and `Severity` has no non-breaking level to report them at.

pub mod bases;
pub mod implementable;
pub mod kind;
pub mod params;
pub mod removed;
pub mod returns;
pub mod scope;
mod view;

use crate::ir::rule::Rule;

/// The Python rules, in the order `breaking.txt` lists them.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(removed::ObjectRemoved),
        Box::new(kind::ObjectChangedKind),
        Box::new(bases::ClassRemovedBase),
        Box::new(params::ParameterRemoved),
        Box::new(params::ParameterMoved),
        Box::new(params::ParameterChangedKind),
        Box::new(params::ParameterChangedRequired),
        Box::new(params::ParameterChangedDefault),
        Box::new(params::ParameterAddedRequired),
        Box::new(params::ParameterChangedType),
        Box::new(returns::ReturnChangedType),
        Box::new(scope::MemberBecameStatic),
        Box::new(scope::MemberBecameInstance),
        Box::new(implementable::MemberAddedToImplementable),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_ids_are_the_breaking_kinds_of_breaking_txt() {
        let listed: Vec<&str> = include_str!("../../../../languages/python/rules/breaking.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .collect();
        let ids: Vec<&str> = rules().iter().map(|r| r.id()).collect();
        assert_eq!(ids, listed);
    }

    #[test]
    fn every_python_rule_is_breaking_and_message_names_the_symbol() {
        for rule in rules() {
            assert_eq!(rule.severity().as_str(), "breaking", "{}", rule.id());
            assert!(rule.message().contains("{symbol}"), "{}", rule.id());
        }
    }
}

/// Builders for the snapshots the rule tests compare.
#[cfg(test)]
pub(crate) mod testing {
    use crate::ir::load::load;
    use crate::ir::rule::{Finding, Rule, SnapshotPair};
    use crate::model::{
        Kind, Param, ParamKind, Signature, Snapshot, SourceInfo, Supertype, Symbol, TypeRef,
        Visibility,
    };
    use rusqlite::Connection;

    /// A snapshot holding the package `pkg` and the given symbols.
    pub fn package(members: Vec<Symbol>) -> Snapshot {
        let mut symbols = vec![public(Symbol::new("pkg", Kind::Package, "pkg"), None)];
        symbols.extend(members);
        Snapshot {
            schema_version: 1,
            language: "python".into(),
            package: "pkg".into(),
            source: SourceInfo {
                tool: "griffe".into(),
                tool_version: None,
                format_version: None,
            },
            symbols,
            unresolved: vec![],
        }
    }

    fn public(mut s: Symbol, parent: Option<&str>) -> Symbol {
        s.visibility = Visibility::Public;
        s.parent = parent.map(String::from);
        s
    }

    /// A public member of `parent`, named by the last segment of its id.
    pub fn member(id: &str, kind: Kind, parent: &str) -> Symbol {
        let name = id.rsplit('.').next().unwrap_or(id);
        public(Symbol::new(id, kind, name), Some(parent))
    }

    pub fn class(id: &str, parent: &str) -> Symbol {
        member(id, Kind::Class, parent)
    }

    /// A callable with the given parameters and return type text.
    pub fn function(
        id: &str,
        kind: Kind,
        parent: &str,
        params: Vec<Param>,
        returns: Option<&str>,
    ) -> Symbol {
        let mut s = member(id, kind, parent);
        s.signature = Some(Signature {
            params,
            returns: returns.map(TypeRef::text),
            throws: vec![],
        });
        s
    }

    pub fn param(name: &str, kind: ParamKind, optional: bool, default: Option<&str>) -> Param {
        Param {
            name: name.into(),
            kind,
            ty: None,
            optional,
            default: default.map(String::from),
        }
    }

    /// An import alias `parent.name` whose resolved target is `target`, as the adapter emits it.
    pub fn alias(name: &str, parent: &str, target: &str) -> Symbol {
        let mut s = public(
            Symbol::new(format!("{parent}.{name}"), Kind::Other, name),
            Some(parent),
        );
        s.ext
            .insert("alias_of".into(), serde_json::Value::from(target));
        s
    }

    /// An `extends` supertype written as `text`.
    pub fn base(text: &str) -> Supertype {
        Supertype {
            relation: "extends".into(),
            ty: TypeRef::text(text),
        }
    }

    /// The snapshot with one symbol removed by id.
    pub fn without(snap: &Snapshot, id: &str) -> Snapshot {
        let mut out = snap.clone();
        out.symbols.retain(|s| s.id != id);
        assert_eq!(out.symbols.len() + 1, snap.symbols.len(), "{id} not found");
        out
    }

    /// Loads both snapshots into one database and runs the rule over them.
    pub fn run(rule: &impl Rule, old: &Snapshot, new: &Snapshot) -> Vec<Finding> {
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
}
