//! Name resolution inside the dump: the qualified-name index and the path lookups it serves.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn index_node(&mut self, path: &str, node: &'a Value) {
        self.index.insert(path.to_string(), node);
        if let Some(m) = members(node) {
            for (n, c) in m {
                self.index_node(&format!("{path}.{n}"), c);
            }
        }
    }
    /// Follow alias nodes (also through aliased prefixes) to the canonical path.
    pub(super) fn resolve_path(&self, path: &str) -> String {
        let mut cur = path.to_string();
        for _ in 0..32 {
            if let Some(n) = self.index.get(&cur) {
                if kind_of(n) == "alias"
                    && let Some(t) = n.get("target_path").and_then(Value::as_str)
                {
                    cur = t.to_string();
                    continue;
                }
                return cur;
            }
            let segs: Vec<&str> = cur.split('.').collect();
            let mut moved = false;
            for i in (1..segs.len()).rev() {
                let prefix = segs[..i].join(".");
                if let Some(n) = self.index.get(&prefix) {
                    if kind_of(n) == "alias"
                        && let Some(t) = n.get("target_path").and_then(Value::as_str)
                    {
                        cur = format!("{t}.{}", segs[i..].join("."));
                        moved = true;
                    }
                    break;
                }
            }
            if !moved {
                return cur;
            }
        }
        cur
    }
    pub(super) fn module_of(&self, path: &str) -> String {
        let mut p = path.to_string();
        loop {
            if self.index.get(&p).is_some_and(|n| kind_of(n) == "module") {
                return p;
            }
            match p.rfind('.') {
                Some(i) => p.truncate(i),
                None => return p,
            }
        }
    }
    /// Resolve a dotted name used inside module `scope` to a (canonical) path.
    pub(super) fn resolve_name(&self, scope: &str, dotted: &str) -> Option<String> {
        let mut parts = dotted.splitn(2, '.');
        let first = parts.next()?;
        let rest = parts.next();
        let module = self.index.get(scope)?;
        let base = if members(module).is_some_and(|m| m.contains_key(first)) {
            format!("{scope}.{first}")
        } else {
            module
                .get("imports")
                .and_then(|i| i.get(first))
                .and_then(Value::as_str)?
                .to_string()
        };
        let full = match rest {
            Some(r) => format!("{base}.{r}"),
            None => base,
        };
        Some(self.resolve_path(&full))
    }
    /// Whether `root` is the root of the analysed package (one of the dump's packages).
    pub(super) fn is_own(&self, root: &str) -> bool {
        self.roots.iter().any(|r| r == root)
    }
}
