//! Reads a module's `__all__` exports, which decide which of its members are public.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn exports_of(&mut self, module: &Value) -> Option<Vec<String>> {
        if let Some(arr) = module.get("exports").and_then(Value::as_array) {
            return Some(arr.iter().map(|x| unquote(&self.text(x))).collect());
        }
        let all = members(module)?.get("__all__")?;
        let v = all.get("value")?;
        let elems = v.get("elements")?.as_array()?;
        Some(elems.iter().map(|x| unquote(&self.text(x))).collect())
    }
}
