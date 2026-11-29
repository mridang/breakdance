//! Reads the deprecation of a symbol from its `@deprecated` decorator or its docstring directive.

use super::*;

impl<'a> Ctx<'a> {
    pub(super) fn deprecation(
        &mut self,
        decs: &[Value],
        docs: Option<&str>,
    ) -> Option<Deprecation> {
        for d in decs {
            let (func, args) = if d.get("cls").and_then(Value::as_str) == Some("ExprCall") {
                (
                    self.text(&d["function"]),
                    d["arguments"].as_array().cloned().unwrap_or_default(),
                )
            } else {
                (self.text(d), vec![])
            };
            if last_seg(&func) != "deprecated" {
                continue;
            }
            let mut dep = Deprecation {
                message: None,
                since: None,
                for_removal: false,
            };
            for (i, a) in args.iter().enumerate() {
                if a.get("cls").and_then(Value::as_str) == Some("ExprKeyword") {
                    let v = self.text(&a["value"]);
                    match a["name"].as_str() {
                        Some("reason") | Some("message") => dep.message = Some(unquote(&v)),
                        Some("version") | Some("since") => dep.since = Some(unquote(&v)),
                        _ => {}
                    }
                } else if i == 0 {
                    let v = self.text(a);
                    if is_quoted(&v) {
                        dep.message = Some(unquote(&v));
                    }
                }
            }
            return Some(dep);
        }
        let docs = docs?;
        let mut lines = docs.lines();
        while let Some(l) = lines.next() {
            if let Some(rest) = l.trim().strip_prefix(".. deprecated::") {
                let since = rest.trim();
                let msg: Vec<&str> = lines
                    .by_ref()
                    .take_while(|l| !l.trim().is_empty() || false)
                    .map(str::trim)
                    .collect();
                return Some(Deprecation {
                    message: if msg.is_empty() {
                        None
                    } else {
                        Some(msg.join(" "))
                    },
                    since: if since.is_empty() {
                        None
                    } else {
                        Some(since.to_string())
                    },
                    for_removal: false,
                });
            }
        }
        None
    }
}
