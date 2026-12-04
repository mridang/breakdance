//! Pairs of old and new members: by path, by group, callables, and the interface test the rules
//! share.

use super::group::Group;
use super::member::Member;
use super::side::Side;

/// Old public members (see `Side::public_members`) paired with every new member at the same path.
pub(crate) fn paired<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Member, &'a Member)> {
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
pub(crate) fn grouped<'a>(
    old: &'a Side,
    new: &'a Side,
) -> Vec<(&'a Member, &'a Member, Group, Group)> {
    paired(old, new)
        .into_iter()
        .filter_map(|(o, n)| Some((o, n, o.group?, n.group?)))
        .collect()
}

/// Pairs of callables (both sides in the callable group).
pub(crate) fn callable_pairs<'a>(old: &'a Side, new: &'a Side) -> Vec<(&'a Member, &'a Member)> {
    grouped(old, new)
        .into_iter()
        .filter(|(_, _, go, gn)| *go == Group::Callable && *gn == Group::Callable)
        .map(|(o, n, _, _)| (o, n))
        .collect()
}

/// True when a container of this name is an interface on that side.
pub(crate) fn is_interface(side: &Side, qualified: &str) -> bool {
    side.by_qualified.get(qualified).is_some_and(|ids| {
        ids.iter()
            .any(|&i| side.members[i].group == Some(Group::Interface))
    })
}

/// Callables and properties: the members a `static` keyword can change.
pub(crate) fn is_member_group(group: Group) -> bool {
    matches!(group, Group::Callable | Group::Property)
}
