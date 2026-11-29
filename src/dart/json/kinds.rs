//! The kind of a top-level declaration, from the section it is listed in and its `kind`.

use super::helpers::{Obj, b, s};
use crate::model::Kind;

/// The kind of a top-level declaration, from the section it is listed in and, for hidden ones, its
/// `kind`. An `interface class` is an interface, which the exposed-interface check looks for.
pub(super) fn kind_of(sec: &str, d: &Obj) -> Kind {
    match sec {
        "classes" | "hidden" if b(d, "interface") => Kind::Interface,
        "classes" => Kind::Class,
        "mixins" => Kind::Mixin,
        "enums" => Kind::Enum,
        "extensions" => Kind::Extension,
        "typedefs" => Kind::TypeAlias,
        "hidden" => match s(d, "kind") {
            Some("mixin") => Kind::Mixin,
            Some("enum") => Kind::Enum,
            Some("class") => Kind::Class,
            _ => Kind::Other,
        },
        _ => Kind::Other,
    }
}
