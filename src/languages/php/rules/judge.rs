//! The dispatch of one PHP breaking-change check to the judge that grades it, for a symbol that
//! exists in both snapshots under the same qualified name.

use crate::languages::php::rules::check::*;
use crate::languages::php::rules::hit::*;
use crate::languages::php::rules::judge_access::*;
use crate::languages::php::rules::judge_arity::*;
use crate::languages::php::rules::judge_class::*;
use crate::languages::php::rules::judge_params::*;
use crate::languages::php::rules::judge_types::*;
use crate::languages::php::rules::judge_value::*;
use crate::languages::php::rules::side::*;
use crate::languages::php::rules::sym::*;

/// Judges one check for one symbol. The check picks the judge, and the judge returns one hit for
/// each breaking change it finds, in the order it finds them.
pub(crate) fn judge(
    check: Check,
    qualified: &str,
    old: &Side,
    new: &Side,
    o: &Sym,
    n: &Sym,
) -> Vec<Hit> {
    match check {
        Check::AncestorRemoved => ancestor_removed(qualified, old, new, o),
        Check::KindChanged { from, to } => kind_changed(qualified, from, to, o, n),
        Check::ModifierAdded { kind, modifier } => modifier_added(qualified, kind, modifier, o, n),
        Check::BecameInternal(group) => became_internal(qualified, group, o, n),
        Check::ConstantValueChanged => constant_value_changed(qualified, o, n),
        Check::VisibilityReduced(kind) => visibility_reduced(qualified, kind, old, o, n),
        Check::PropertyDefaultChanged => property_default_changed(qualified, o, n),
        Check::ScopeChanged(kind) => scope_changed(qualified, kind, o, n),
        Check::PropertyTypeChanged => property_type_changed(qualified, o, n),
        Check::ParameterByReferenceChanged => parameter_by_reference_changed(qualified, o, n),
        Check::ParameterRemoved => parameter_removed(qualified, o, n),
        Check::ParameterAddedRequired => parameter_added_required(qualified, o, n),
        Check::ParameterBecameRequired => parameter_became_required(qualified, o, n),
        Check::InterfaceMethodAdded => vec![],
        Check::ParameterKindChanged => parameter_kind_changed(qualified, o, n),
        Check::ParameterTypeChanged => parameter_type_changed(qualified, o, n),
        Check::ReturnByReferenceChanged => return_by_reference_changed(qualified, o, n),
        Check::ReturnTypeChanged => return_type_changed(qualified, o, n),
    }
}
