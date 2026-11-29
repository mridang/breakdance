//! Rustdoc HTML conversion of item_kind.

use crate::model::Kind;

pub(crate) fn item_kind(kind: &str) -> Kind {
    match kind {
        "struct" => Kind::Struct,
        "enum" => Kind::Enum,
        "union" => Kind::Union,
        "trait" | "traitalias" => Kind::Trait,
        "type" => Kind::TypeAlias,
        "constant" => Kind::Constant,
        "static" => Kind::Variable,
        "macro" | "derive" | "attr" => Kind::Macro,
        _ => Kind::Function,
    }
}
