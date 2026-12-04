//! An old member paired with the new member at the same path, and the comparisons the rules make
//! of that pair.

use super::group::Group;
use super::hit::Hit;
use super::member::Member;
use super::type_text::TypeText;

/// One old member and the new member at the same path.
pub(crate) struct Pair<'a> {
    pub(crate) old: &'a Member,
    pub(crate) new: &'a Member,
}

impl Pair<'_> {
    /// True when both sides have a group, so their kinds can be compared.
    pub(crate) fn is_grouped(&self) -> bool {
        self.old.group.is_some() && self.new.group.is_some()
    }

    /// True when both sides are in the group.
    pub(crate) fn both_are(&self, group: Group) -> bool {
        self.old.group == Some(group) && self.new.group == Some(group)
    }

    /// True when both sides are in a group that passes the test.
    pub(crate) fn both_satisfy(&self, test: fn(Group) -> bool) -> bool {
        self.old.group.is_some_and(test) && self.new.group.is_some_and(test)
    }

    /// True when the old side's group passes the test.
    pub(crate) fn old_satisfies(&self, test: fn(Group) -> bool) -> bool {
        self.old.group.is_some_and(test)
    }

    /// True when the two sides are in different groups.
    pub(crate) fn kind_changed(&self) -> bool {
        self.old.group != self.new.group
    }

    /// The group change as a reader sees it: `class -> interface`.
    pub(crate) fn transition(&self) -> String {
        format!(
            "{} -> {}",
            self.old.group.map_or("", Group::as_str),
            self.new.group.map_or("", Group::as_str)
        )
    }

    /// The value change of a constant, when both sides record a value and they differ.
    pub(crate) fn changed_value(&self) -> Option<Hit> {
        match (&self.old.row.value, &self.new.row.value) {
            (Some(a), Some(b)) if a != b => Some(self.new.hit(format!("{a} -> {b}"))),
            _ => None,
        }
    }

    /// The declared type change of a property, when both sides declare a type and they differ.
    pub(crate) fn changed_type(&self) -> Option<Hit> {
        match (&self.old.ty, &self.new.ty) {
            (Some(a), Some(b)) if a != b => Some(self.new.hit(type_change(a, b))),
            _ => None,
        }
    }

    /// The return type change, when both sides declare one, they differ, and the new type is not
    /// assignable to the old one.
    pub(crate) fn changed_return_type(&self) -> Option<Hit> {
        match (&self.old.returns, &self.new.returns) {
            (Some(a), Some(b)) if a != b && !b.assignable_to(a) => {
                Some(self.new.hit(type_change(a, b)))
            }
            _ => None,
        }
    }

    /// The bases the old member had that the new member no longer lists.
    pub(crate) fn dropped_bases(&self) -> Vec<Hit> {
        self.old
            .bases
            .iter()
            .filter(|&base| !self.new.bases.contains(base))
            .map(|base| self.new.hit(base.clone()))
            .collect()
    }

    /// The positions the old callable had that the new one no longer has.
    pub(crate) fn removed_parameters(&self) -> Vec<Hit> {
        self.old
            .params
            .iter()
            .filter(|p| !self.new.has_param_at(p.position))
            .map(|p| self.new.hit(p.name.clone()))
            .collect()
    }

    /// The new required, non-rest positions that the old callable did not have.
    pub(crate) fn added_required_parameters(&self) -> Vec<Hit> {
        self.new
            .params
            .iter()
            .filter(|q| q.is_required() && !self.old.has_param_at(q.position))
            .map(|q| self.new.hit(q.name.clone()))
            .collect()
    }

    /// The positions that were optional on the old side and are required on the new one.
    pub(crate) fn made_required_parameters(&self) -> Vec<Hit> {
        self.old
            .params
            .iter()
            .filter(|p| p.optional)
            .flat_map(|p| {
                self.new
                    .params
                    .iter()
                    .filter(move |q| q.position == p.position && !q.optional)
                    .map(|q| self.new.hit(q.name.clone()))
            })
            .collect()
    }

    /// The parameters at a position whose declared type text differs and is not a widening.
    pub(crate) fn changed_parameter_types(&self) -> Vec<Hit> {
        self.old
            .params
            .iter()
            .flat_map(|p| {
                self.new
                    .params
                    .iter()
                    .filter(move |q| q.position == p.position && q.ty != p.ty && !p.widened_to(q))
                    .map(move |q| {
                        self.new
                            .hit(format!("{}: {} -> {}", p.name, p.type_str(), q.type_str()))
                    })
            })
            .collect()
    }

    /// The parameters at a position whose default value text differs on both sides.
    pub(crate) fn changed_parameter_defaults(&self) -> Vec<Hit> {
        self.old
            .params
            .iter()
            .flat_map(|p| {
                self.new
                    .params
                    .iter()
                    .filter(move |q| q.position == p.position)
                    .filter_map(move |q| match (&p.default, &q.default) {
                        (Some(a), Some(b)) if a != b => {
                            Some(self.new.hit(format!("{}: {a} -> {b}", p.name)))
                        }
                        _ => None,
                    })
            })
            .collect()
    }

    /// The parameters at a position that changed between a rest and a fixed parameter.
    pub(crate) fn changed_parameter_kinds(&self) -> Vec<Hit> {
        self.old
            .params
            .iter()
            .flat_map(|p| {
                self.new
                    .params
                    .iter()
                    .filter(move |q| q.position == p.position && p.variadic != q.variadic)
                    .map(|q| self.new.hit(q.name.clone()))
            })
            .collect()
    }
}

/// A declared type change as a reader sees it: `old -> new`.
fn type_change(old: &TypeText, new: &TypeText) -> String {
    format!("{} -> {}", old.as_str(), new.as_str())
}
