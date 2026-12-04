//! The facts the Swift rules compare: each snapshot's public symbols, the pairs present on both
//! sides, and the names that existed before. Each class answers the questions its rules ask.

mod change;
mod names;
mod public;
mod public_set;
mod side;
mod sides;

pub(super) use names::Names;
pub(super) use sides::Sides;
