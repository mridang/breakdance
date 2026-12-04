//! Whether a constructor builds its own instance or returns another.

/// The kind of a constructor.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ctor {
    Generative,
    Factory,
}
