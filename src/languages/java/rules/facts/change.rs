//! The two sides of one comparison, and the questions the breakage rules ask of the pair.

use super::{Distinct, Side, Sym};
use crate::ir::rule::{Finding, Rule, SnapshotPair, render};
use crate::ir::vocab::{Modifier, SymbolKind};
use anyhow::Result;
use rusqlite::Connection;

/// The old and the new side of one comparison. Each question a rule asks is a method here, named
/// after the change it finds, and returns the qualified names of the symbols it reports.
pub(crate) struct Change {
    old: Side,
    new: Side,
}

impl Change {
    /// Loads both sides of the snapshot pair from one connection.
    pub(crate) fn load(conn: &Connection, pair: SnapshotPair) -> Result<Change> {
        Ok(Change {
            old: Side::load(conn, pair.old)?,
            new: Side::load(conn, pair.new)?,
        })
    }

    /// Turns the symbols a rule reports into findings. A symbol reported twice is reported once.
    /// The kind and the location come from the old side, where every reported symbol lives.
    pub(crate) fn report(&self, rule: &dyn Rule, hits: Vec<String>) -> Vec<Finding> {
        Distinct::of(hits)
            .into_vec()
            .into_iter()
            .map(|symbol| {
                let sym: Option<&Sym> = self.old.get(&symbol);
                let kind = sym
                    .map(|s| match s.kind {
                        Some(kind) => kind.as_str().to_string(),
                        None => s.source_kind.clone(),
                    })
                    .unwrap_or_default();
                Finding {
                    rule: rule.id(),
                    severity: rule.severity(),
                    message: render(rule.message(), &[("kind", &kind), ("symbol", &symbol)]),
                    file: sym.and_then(|s| s.file.clone()),
                    line: sym.and_then(|s| s.line),
                    symbol,
                }
            })
            .collect()
    }

    /// The public symbols on both sides, each with its old and its new symbol.
    fn public_pairs(&self) -> impl Iterator<Item = (&Sym, &Sym)> + '_ {
        self.old
            .symbols()
            .iter()
            .filter(|o| self.old.is_public(&o.qualified) && self.new.is_public(&o.qualified))
            .filter_map(|o| self.new.get(&o.qualified).map(|n| (o, n)))
    }

    /// Public types that change between class, interface, enum and annotation type.
    pub(crate) fn kind_changed_types(&self) -> Vec<String> {
        self.public_pairs()
            .filter(|(o, n)| o.is_type() && n.is_type() && o.kind != n.kind)
            .map(|(o, _)| o.qualified.clone())
            .collect()
    }

    /// Public classes that gain the abstract modifier.
    pub(crate) fn classes_made_abstract(&self) -> Vec<String> {
        self.gained_modifier(SymbolKind::Class, Modifier::Abstract)
    }

    /// Public classes that gain the final modifier.
    pub(crate) fn classes_made_final(&self) -> Vec<String> {
        self.gained_modifier(SymbolKind::Class, Modifier::Final)
    }

    /// The public symbols of `kind` that gain `modifier` on the new side.
    fn gained_modifier(&self, kind: SymbolKind, modifier: Modifier) -> Vec<String> {
        self.public_pairs()
            .filter(|(o, n)| {
                o.is_kind(kind)
                    && n.is_kind(kind)
                    && !o.has_modifier(modifier)
                    && n.has_modifier(modifier)
            })
            .map(|(o, _)| o.qualified.clone())
            .collect()
    }

    /// Public types that narrow to a lower access level, with public containers.
    pub(crate) fn narrowed_types(&self) -> Vec<String> {
        self.old
            .symbols()
            .iter()
            .filter(|o| self.old.is_public(&o.qualified) && o.is_type())
            .filter(|o| {
                self.new
                    .get(&o.qualified)
                    .is_some_and(|now| o.narrows_to(now))
            })
            .map(|o| o.qualified.clone())
            .collect()
    }

    /// Members of public containers, keeping their id, that narrow to a lower access level.
    pub(crate) fn narrowed_members(&self) -> Vec<String> {
        self.old
            .symbols()
            .iter()
            .filter(|c| self.old.is_public(&c.qualified))
            .flat_map(|c| self.old.own_members(&c.qualified))
            .filter(|m| {
                matches!(
                    m.kind,
                    Some(
                        SymbolKind::Method
                            | SymbolKind::Field
                            | SymbolKind::Constant
                            | SymbolKind::Constructor
                            | SymbolKind::EnumMember
                    )
                )
            })
            .filter(|m| {
                self.new
                    .get(&m.qualified)
                    .is_some_and(|now| now.kind == m.kind && m.narrows_to(now))
            })
            .map(|m| m.qualified.clone())
            .collect()
    }

    /// Public classes that gain an abstract method on the new side.
    pub(crate) fn abstract_methods_added_to_classes(&self) -> Vec<String> {
        self.abstract_methods_added(SymbolKind::Class)
    }

    /// Public interfaces that gain an abstract method on the new side.
    pub(crate) fn abstract_methods_added_to_interfaces(&self) -> Vec<String> {
        self.abstract_methods_added(SymbolKind::Interface)
    }

    /// Public containers of `kind` that declare an abstract method the old side did not have.
    /// A class counts only when it is abstract itself.
    fn abstract_methods_added(&self, kind: SymbolKind) -> Vec<String> {
        self.new
            .symbols()
            .iter()
            .filter(|c| {
                c.is_kind(kind)
                    && self.new.is_public(&c.qualified)
                    && self.old.is_public(&c.qualified)
            })
            .filter(|c| self.old.get(&c.qualified).is_some_and(|o| o.is_kind(kind)))
            .filter(|c| kind != SymbolKind::Class || c.has_modifier(Modifier::Abstract))
            .filter(|c| {
                self.new.own_members(&c.qualified).iter().any(|m| {
                    m.is_kind(SymbolKind::Method)
                        && m.has_modifier(Modifier::Abstract)
                        && !self.old.has_member(&c.qualified, m.signature())
                })
            })
            .map(|c| c.qualified.clone())
            .collect()
    }

    /// Public or protected constants of public containers whose value differs on the new side.
    pub(crate) fn constant_values_changed(&self) -> Vec<String> {
        self.old
            .symbols()
            .iter()
            .filter(|o| {
                o.is_kind(SymbolKind::Constant)
                    && o.is_public_or_protected()
                    && self.old.is_in_public_container(o)
            })
            .filter(|o| {
                self.new.get(&o.qualified).is_some_and(|n| {
                    n.is_kind(SymbolKind::Constant)
                        && matches!((&o.value, &n.value), (Some(a), Some(b)) if a != b)
                })
            })
            .map(|o| o.qualified.clone())
            .collect()
    }

    /// Public or protected fields and constants of public containers with another declared type.
    pub(crate) fn field_type_changes(&self) -> Vec<String> {
        self.old
            .symbols()
            .iter()
            .filter(|o| {
                matches!(o.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                    && o.is_public_or_protected()
                    && self.old.is_in_public_container(o)
            })
            .filter(|o| {
                self.new
                    .get(&o.qualified)
                    .is_some_and(|n| n.kind == o.kind && n.type_text != o.type_text)
            })
            .map(|o| o.qualified.clone())
            .collect()
    }

    /// Public or protected methods of public containers with another result type.
    pub(crate) fn return_type_changes(&self) -> Vec<String> {
        self.old
            .symbols()
            .iter()
            .filter(|o| {
                o.is_kind(SymbolKind::Method)
                    && o.is_public_or_protected()
                    && self.old.is_in_public_container(o)
            })
            .filter(|o| {
                self.new.get(&o.qualified).is_some_and(|n| {
                    n.is_kind(SymbolKind::Method)
                        && o.returns.is_some()
                        && n.returns.is_some()
                        && n.returns != o.returns
                })
            })
            .map(|o| o.qualified.clone())
            .collect()
    }

    /// Public or protected fields of public containers that become final.
    pub(crate) fn fields_made_final(&self) -> Vec<String> {
        self.modifier_toggled(SymbolKind::Field, Modifier::Final, true)
    }

    /// Public or protected fields of public containers that become static.
    pub(crate) fn fields_made_static(&self) -> Vec<String> {
        self.modifier_toggled(SymbolKind::Field, Modifier::Static, true)
    }

    /// Public or protected static fields of public containers that become instance fields.
    pub(crate) fn fields_made_instance(&self) -> Vec<String> {
        self.modifier_toggled(SymbolKind::Field, Modifier::Static, false)
    }

    /// Public or protected methods of public containers that become static.
    pub(crate) fn methods_made_static(&self) -> Vec<String> {
        self.modifier_toggled(SymbolKind::Method, Modifier::Static, true)
    }

    /// Public or protected static methods of public containers that become instance methods.
    pub(crate) fn methods_made_instance(&self) -> Vec<String> {
        self.modifier_toggled(SymbolKind::Method, Modifier::Static, false)
    }

    /// A public or protected member of a public container, of `kind`, that gains (`gained`) or
    /// loses `modifier`. The member keeps its id, so the change shows on the same symbol.
    fn modifier_toggled(&self, kind: SymbolKind, modifier: Modifier, gained: bool) -> Vec<String> {
        self.old
            .symbols()
            .iter()
            .filter(|o| {
                o.is_kind(kind) && o.is_public_or_protected() && self.old.is_in_public_container(o)
            })
            .filter(|o| {
                self.new.get(&o.qualified).is_some_and(|n| {
                    let had = o.has_modifier(modifier);
                    let has = n.has_modifier(modifier);
                    n.is_kind(kind) && had != has && has == gained
                })
            })
            .map(|o| o.qualified.clone())
            .collect()
    }

    /// Public or protected methods of public containers that become final, declared or inherited.
    /// A declared method reports itself; an inherited one reports the container.
    pub(crate) fn methods_made_final(&self) -> Vec<String> {
        self.old
            .symbols()
            .iter()
            .filter(|c| self.old.is_public(&c.qualified))
            .flat_map(|c| {
                let container = c.qualified.as_str();
                self.old
                    .members(container)
                    .iter()
                    .filter_map(move |member| {
                        self.old
                            .get(&member.id)
                            .map(|before| (container, member, before))
                    })
                    .filter(|(_, _, before)| {
                        before.is_kind(SymbolKind::Method)
                            && before.is_public_or_protected()
                            && !before.has_modifier(Modifier::Final)
                    })
                    .filter(move |(_, member, _)| {
                        self.new
                            .declarations(container, &member.sig)
                            .iter()
                            .any(|id| {
                                self.new.get(id).is_some_and(|now| {
                                    now.is_kind(SymbolKind::Method)
                                        && now.has_modifier(Modifier::Final)
                                })
                            })
                    })
                    .map(move |(_, _, before)| {
                        if before.is_declared_by(container) {
                            before.qualified.clone()
                        } else {
                            container.to_string()
                        }
                    })
            })
            .collect()
    }

    /// Members of public containers that the new side no longer has, for which `keep` holds. `keep`
    /// gets the member and whether its container declares it itself. The symbol reported is the
    /// member for a member the container declares (`inherited` false), or the container for one it
    /// inherited (`inherited` true), since the container lost it.
    fn removed(&self, keep: impl Fn(&Sym, bool) -> bool, inherited: bool) -> Vec<String> {
        self.old
            .symbols()
            .iter()
            .filter(|c| self.old.is_public(&c.qualified))
            .flat_map(|c| {
                let container = c.qualified.as_str();
                self.old
                    .members(container)
                    .iter()
                    .map(move |member| (container, member))
            })
            .filter_map(|(container, member)| {
                self.old.get(&member.id).map(|sym| (container, member, sym))
            })
            .filter(|(container, member, sym)| {
                keep(sym, sym.is_declared_by(container))
                    && !self.new.has_member(container, &member.sig)
            })
            .map(|(container, _, sym)| {
                if inherited {
                    container.to_string()
                } else {
                    sym.qualified.clone()
                }
            })
            .collect()
    }

    /// Public or protected constructors of public classes that are gone.
    pub(crate) fn declared_constructors_removed(&self) -> Vec<String> {
        self.removed(
            |m, own| own && m.is_kind(SymbolKind::Constructor) && m.is_public_or_protected(),
            false,
        )
    }

    /// Any constant of a public enum, whatever its access, that is gone.
    pub(crate) fn enum_constants_removed(&self) -> Vec<String> {
        self.removed(|m, own| own && m.is_kind(SymbolKind::EnumMember), false)
    }

    /// Public or protected fields and constants declared by a public class that are gone.
    pub(crate) fn declared_fields_removed(&self) -> Vec<String> {
        self.removed(
            |m, own| {
                own && matches!(m.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                    && m.is_public_or_protected()
            },
            false,
        )
    }

    /// Public or protected methods declared by a public class that are gone.
    pub(crate) fn declared_methods_removed(&self) -> Vec<String> {
        self.removed(
            |m, own| own && m.is_kind(SymbolKind::Method) && m.is_public_or_protected(),
            false,
        )
    }

    /// Public or protected fields and constants that a public class inherited and no longer has.
    pub(crate) fn inherited_fields_removed(&self) -> Vec<String> {
        self.removed(
            |m, own| {
                !own && matches!(m.kind, Some(SymbolKind::Field | SymbolKind::Constant))
                    && m.is_public_or_protected()
            },
            true,
        )
    }

    /// Public or protected methods that a public class inherited and no longer has.
    pub(crate) fn inherited_methods_removed(&self) -> Vec<String> {
        self.removed(
            |m, own| !own && m.is_kind(SymbolKind::Method) && m.is_public_or_protected(),
            true,
        )
    }

    /// Public or protected types nested in a public class that are gone.
    pub(crate) fn nested_types_removed(&self) -> Vec<String> {
        self.removed(
            |m, own| own && m.is_type() && m.is_public_or_protected(),
            false,
        )
    }

    /// Public types that no longer reach a direct supertype they had, neither directly nor through
    /// a new supertype. The supertype is compared by the name the IR gives it on each side.
    pub(crate) fn supertypes_removed(&self) -> Vec<String> {
        self.public_pairs()
            .filter(|(o, _)| !o.supers.is_empty())
            .filter(|(o, _)| {
                let reached = self.new.reaches(&o.qualified);
                o.supers.iter().any(|t| !reached.contains(t))
            })
            .map(|(o, _)| o.qualified.clone())
            .collect()
    }
}
