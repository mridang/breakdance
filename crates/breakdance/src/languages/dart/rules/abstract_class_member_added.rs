//! The Dart review rule that a member was added to an abstract class others can implement.

use super::interface_member_added::InterfaceMemberAdded;
use super::prelude::*;
use crate::ir::taxonomy::Impact;

/// ABSTRACT_CLASS_MEMBER_ADDED catches a public instance member added to an abstract class that
/// others can implement and extend, meaning it is not final, sealed or base.
///
/// Example: `abstract class Store` gains `int count() => 1;`. Every class that implements `Store`
/// must add `count`, and so must a class that extends it when the new member has no body.
///
/// It is a review finding, not a break, because dartdoc lists an abstract member and a concrete one
/// the same way, so the page cannot tell whether a class that extends the type must add it.
/// Exceptions: a member added to an interface type, which nothing can extend, is
/// INTERFACE_MEMBER_ADDED's, and a type that others cannot implement is not reported.
pub struct AbstractClassMemberAdded;

impl Compare for AbstractClassMemberAdded {
    const SPEC: RuleSpec = RuleSpec {
        id: "ABSTRACT_CLASS_MEMBER_ADDED",
        severity: Severity::Review,
        category: Category::Added,
        codes: &[Code::MemberRequirementAdded],
        message: "public {symbol} was added to an abstract class that others can implement",
    };

    fn hits(change: &Change) -> Vec<Hit> {
        let new = change.head();
        let added = change.added_by_name().into_iter().filter(|member| {
            new.parent_of(member).is_some_and(|parent| {
                InterfaceMemberAdded::is_implementable(parent)
                    && !InterfaceMemberAdded::is_interface_only(parent)
                    && InterfaceMemberAdded::was_implementable(change, parent)
                    && InterfaceMemberAdded::is_obligation(member)
            })
        });
        Hit::distinct(
            added
                .map(|member| Hit::at(member).impact(Impact::Behavior))
                .collect(),
        )
    }
}
