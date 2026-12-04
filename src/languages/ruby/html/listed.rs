//! What a page's summary says about one member: its visibility and whether it is deprecated.

use crate::languages::ruby::dump::Access;

/// One summary entry. A member the summary does not list has no visibility and is not deprecated.
#[derive(Clone, Copy, Default)]
pub(crate) struct Listed {
    pub(crate) visibility: Option<Access>,
    pub(crate) deprecated: bool,
}
