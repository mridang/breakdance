//! Availability: the deprecation a symbol carries.

use crate::languages::swift::dump::Availability;
use crate::model::Deprecation;

/// The deprecation an availability list implies, or `None` when no entry is unconditionally
/// deprecated. The page's badge gives no version or message, so the deprecation carries neither.
pub(crate) fn deprecation(avail: &[Availability]) -> Option<Deprecation> {
    avail
        .iter()
        .any(|a| a.unconditionally_deprecated)
        .then_some(Deprecation {
            message: None,
            since: None,
            for_removal: false,
        })
}
