//! The PARAMETER_* breakage kinds: six from Griffe's Parameter*Breakage classes, and
//! PARAMETER_CHANGED_TYPE, which Griffe does not yield. Each reads the parameter lists of a
//! function pair. A detail is the parameter name, or `name: old -> new`.

#[macro_use]
mod macros;
mod check;
mod detail;
mod load;
mod position;
mod positional;
mod values;

pub use positional::*;
pub use values::*;
