//! Works out whether a class is a protocol, an enum, a dataclass or a plain class.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn class_kind(&mut self, node: &Value, scope: &str, depth: u32) -> Kind {
        let bases = node
            .get("bases")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for b in &bases {
            let bt = self.text(b.get("left").unwrap_or(b));
            let resolved = self.resolve_name(scope, &bt).unwrap_or_else(|| bt.clone());
            match last_seg(&resolved) {
                "Protocol" => return Kind::Protocol,
                "Enum" | "IntEnum" | "StrEnum" | "Flag" | "IntFlag" | "ReprEnum" => {
                    return Kind::Enum;
                }
                "NamedTuple" | "TypedDict" => return Kind::Struct,
                _ => {}
            }
            if depth < 16
                && let Some(bn) = self.index.get(&resolved).copied()
                && kind_of(bn) == "class"
            {
                let bscope = self.module_of(&resolved);
                if self.class_kind(bn, &bscope, depth + 1) == Kind::Enum {
                    return Kind::Enum;
                }
            }
        }
        Kind::Class
    }
}
