//! How far a symbol can be reached from outside, ranked so that a larger rank is more visible.

use crate::ir::vocab::Visibility;

/// The reach of one symbol: its visibility, which can be compared with another's.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Reach(Visibility);

impl Reach {
    /// The reach of a symbol with the given visibility.
    pub(crate) fn new(visibility: Visibility) -> Self {
        Self(visibility)
    }

    /// The rank of the reach: public is highest, private is lowest.
    fn rank(self) -> u8 {
        match self.0 {
            Visibility::Public => 3,
            Visibility::Protected => 2,
            Visibility::Internal => 1,
            Visibility::Private => 0,
        }
    }

    /// Whether this reach is strictly smaller than the before-reach.
    pub(crate) fn is_narrower_than(self, before: Reach) -> bool {
        self.rank() < before.rank()
    }

    /// The visibility word a message prints, such as `protected`.
    pub(crate) fn word(self) -> &'static str {
        self.0.as_str()
    }
}
