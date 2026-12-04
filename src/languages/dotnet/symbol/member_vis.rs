//! Works out the effective visibility of a member from its own keyword and its owning type.

use crate::languages::dotnet::text::visibility::rank;
use crate::model::Visibility;

/// A member is never more visible than its type, and a protected member of a sealed or static
/// type is reported internal.
pub(crate) fn member_visibility(
    type_vis: Visibility,
    sealed_or_static: bool,
    own: Visibility,
) -> Visibility {
    let mut vis = if rank(type_vis) < rank(own) {
        type_vis
    } else {
        own
    };
    if vis == Visibility::Protected && sealed_or_static {
        vis = Visibility::Internal;
    }
    vis
}
