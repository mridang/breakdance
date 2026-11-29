//! Converts a field, enum constant or record component record: its type and constant value.

use super::context::Ctx;
use super::type_ref::parse_type;
use crate::java::dump::JMember;
use crate::model::{Kind, Symbol};
use serde_json::json;

/// Builds the symbol of a field, enum constant or record component. A static final field with a
/// constant value is a constant; an enum constant keeps its ordinal.
pub(crate) fn field_symbol(
    m: &JMember,
    parent: &str,
    cx: &Ctx,
    mods: &[String],
    ordinal: Option<usize>,
    nul: bool,
) -> Symbol {
    let id = format!("{parent}#{}", m.name);
    let kind = match m.kind.as_str() {
        "ENUM_CONSTANT" => Kind::EnumCase,
        "RECORD_COMPONENT" => Kind::Property,
        _ if m.constant_value.is_some()
            && mods.iter().any(|x| x == "static")
            && mods.iter().any(|x| x == "final") =>
        {
            Kind::Constant
        }
        _ => Kind::Field,
    };
    let mut s = Symbol::new(id, kind, m.name.clone());
    s.ty = m.ty.as_deref().map(|t| parse_type(t, cx, nul));
    s.value = m.constant_value.clone();
    if m.kind == "RECORD_COMPONENT" {
        s.ext.insert("record_component".into(), json!(true));
    }
    if let Some(o) = ordinal {
        s.ext.insert("ordinal".into(), json!(o));
    }
    s
}
