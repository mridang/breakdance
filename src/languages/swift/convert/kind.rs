//! The symbol kinds: the declaration keyword of each kind and the snapshot kind it maps to.

use crate::languages::swift::dump::Sym;
use crate::model::Kind;

/// The keywords that introduce a declaration of the given `swift.*` kind.
pub(crate) fn introducers(kind: &str) -> &'static [&'static str] {
    match kind {
        "swift.struct" => &["struct"],
        "swift.class" => &["class", "actor"],
        "swift.enum" => &["enum"],
        "swift.protocol" => &["protocol"],
        "swift.typealias" => &["typealias"],
        "swift.enum.case" => &["case"],
        "swift.init" => &["init"],
        "swift.method" | "swift.type.method" | "swift.func" | "swift.func.op" => &["func"],
        "swift.property" | "swift.type.property" | "swift.var" | "swift.ivar" => &["var", "let"],
        "swift.subscript" | "swift.type.subscript" => &["subscript"],
        "swift.associatedtype" => &["associatedtype"],
        "swift.macro" => &["macro"],
        "swift.deinit" => &["deinit"],
        "swift.extension" => &["extension"],
        _ => &[],
    }
}

/// The snapshot kind of a `swift.*` kind. A function outside any type is a function, inside one
/// it is a method.
pub(crate) fn kind_of(id: &str, has_parent: bool) -> Kind {
    match id {
        "swift.struct" => Kind::Struct,
        "swift.class" => Kind::Class,
        "swift.enum" => Kind::Enum,
        "swift.protocol" => Kind::Protocol,
        "swift.typealias" | "swift.associatedtype" => Kind::TypeAlias,
        "swift.enum.case" => Kind::EnumCase,
        "swift.init" => Kind::Constructor,
        "swift.method"
        | "swift.type.method"
        | "swift.subscript"
        | "swift.type.subscript"
        | "swift.deinit" => Kind::Method,
        "swift.func" | "swift.func.op" => {
            if has_parent {
                Kind::Method
            } else {
                Kind::Function
            }
        }
        "swift.property" | "swift.type.property" => Kind::Property,
        "swift.var" => Kind::Variable,
        "swift.ivar" => Kind::Field,
        "swift.macro" => Kind::Macro,
        "swift.extension" => Kind::Extension,
        _ => Kind::Other,
    }
}

/// The index of the keyword fragment that introduces the declaration, or `None` when no keyword
/// of the symbol's kind is present.
pub(crate) fn intro_index(s: &Sym) -> Option<usize> {
    let set = introducers(&s.kind.identifier);
    s.decl
        .iter()
        .position(|f| f.kind == "keyword" && set.contains(&f.spelling.as_str()))
}
