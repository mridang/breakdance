//! Rustdoc JSON conversion of emit_fields.

use crate::model::Kind;

use super::*;

impl Ctx<'_> {
    pub(crate) fn emit_fields(
        &self,
        ids: &[Option<u64>],
        owner: &str,
        out: &mut Out,
    ) -> Vec<String> {
        let mut names = vec![];
        for (pos, f) in ids.iter().enumerate() {
            let Some(item) = f.and_then(|f| self.index.get(&f)) else {
                continue;
            };
            let name = item["name"]
                .as_str()
                .map(String::from)
                .unwrap_or_else(|| pos.to_string());
            let inner = item_kind(item).1;
            let mut s = self.base(
                item,
                format!("{owner}.{name}"),
                Kind::Field,
                &name,
                Some(owner.to_string()),
            );
            s.ty = Some(self.tref(inner));
            out.syms.push(s);
            names.push(name);
        }
        names
    }
}
