//! Maps the DocFX member kind, and the C# modifiers, to the symbol kind of a member.

use crate::languages::dotnet::raw::node::Node;
use crate::model::*;

/// Returns the symbol kind of a member, or `None` after recording an unknown DocFX kind.
pub(crate) fn member_kind(
    m: &Node,
    mods: &[String],
    is_enum: bool,
    unresolved: &mut Vec<Unresolved>,
) -> Option<Kind> {
    let kind = match m.kind.as_str() {
        "constructor" => Kind::Constructor,
        "method" | "operator" => Kind::Method,
        "property" => Kind::Property,
        "field" if is_enum => Kind::EnumCase,
        "field" if mods.iter().any(|x| x == "const") => Kind::Constant,
        "field" => Kind::Field,
        "event" => Kind::Event,
        other => {
            unresolved.push(Unresolved {
                symbol: Some(m.uid.clone()),
                reason: format!("unknown DocFX member kind {other:?}, skipped"),
            });
            return None;
        }
    };
    Some(kind)
}
