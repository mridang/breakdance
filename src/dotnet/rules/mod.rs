//! .NET breakage rules over the IR. A C# public API change breaks callers when it removes or
//! narrows a member, adds a parameter callers must pass, seals, abstracts or un-virtualises a
//! member, changes static-ness or kind, removes a property setter, adds an abstract member to an
//! interface that others implement, or adds a constraint to a type parameter. Changing a type, a
//! return type, a parameter type or a base list is only a review finding.
//!
//! Only API symbols take part: public or protected and not hidden by `EditorBrowsable(Never)`
//! (the adapter's `internal` flag). A hidden or internal symbol never breaks a consumer.
//! Each rule loads both snapshots once with bulk typed queries and compares them by qualified
//! name. The comparisons are the same ones the former native diff made, except where a .NET rule is
//! stricter or looser; see the research notes.

mod compare;
mod constraints;
mod fields;
mod hit;
mod load;
mod members;
mod modifiers;
mod parameters;
mod removal;
mod shape;
mod side;
mod spec;
mod supertypes;
mod types;

use crate::ir::rule::Rule;
use constraints::{TypeConstraintAdded, TypeParametersChanged};
use fields::{ConstantValueChanged, ReadonlyAdded};
use members::interfaces::InterfaceMemberAdded;
use members::setter::SetterRemoved;
use modifiers::sealed::{AbstractAdded, SealedAdded};
use modifiers::virtual_static::{StaticChanged, VirtualRemoved};
use parameters::changes::ParameterChangedDefault;
use parameters::passing::{ParameterByReferenceChanged, ParameterKindChanged};
use parameters::required::{ParameterBecameRequired, RequiredParameterAdded};
use parameters::review::{ParameterRemoved, ParameterTypeChanged};
use removal::{ProtectedRemoved, PublicRemoved};
use shape::{KindChanged, VisibilityNarrowed};
use spec::Typed;
use supertypes::SupertypesChanged;
use types::{ReturnTypeChanged, TypeChanged};

/// The rules of the .NET language, in the order they run.
pub fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Typed::<PublicRemoved>::boxed(),
        Typed::<ProtectedRemoved>::boxed(),
        Typed::<VisibilityNarrowed>::boxed(),
        Typed::<KindChanged>::boxed(),
        Typed::<RequiredParameterAdded>::boxed(),
        Typed::<SealedAdded>::boxed(),
        Typed::<AbstractAdded>::boxed(),
        Typed::<VirtualRemoved>::boxed(),
        Typed::<StaticChanged>::boxed(),
        Typed::<InterfaceMemberAdded>::boxed(),
        Typed::<SetterRemoved>::boxed(),
        Typed::<TypeConstraintAdded>::boxed(),
        Typed::<TypeChanged>::boxed(),
        Typed::<ReturnTypeChanged>::boxed(),
        Typed::<ParameterTypeChanged>::boxed(),
        Typed::<ParameterRemoved>::boxed(),
        Typed::<SupertypesChanged>::boxed(),
        Typed::<TypeParametersChanged>::boxed(),
        Typed::<ReadonlyAdded>::boxed(),
        Typed::<ConstantValueChanged>::boxed(),
        Typed::<ParameterChangedDefault>::boxed(),
        Typed::<ParameterBecameRequired>::boxed(),
        Typed::<ParameterKindChanged>::boxed(),
        Typed::<ParameterByReferenceChanged>::boxed(),
    ]
}
