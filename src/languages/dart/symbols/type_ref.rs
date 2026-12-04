//! Reads a type from its text and resolves its origin and target from the names the package
//! declares and references.

use super::context::Context;
use crate::base::html::collapse_whitespace;
use crate::languages::dart::builtins::BUILTINS;
use crate::model::{Origin, TypeRef};

impl Context {
    /// Reads a type from its text. An external type takes its own id as its target, the id its
    /// own extraction would name it.
    pub(super) fn type_ref(&self, text: &str, nullable: Option<bool>) -> TypeRef {
        let text = collapse_whitespace(text);
        let (base, q) = match text.strip_suffix('?') {
            Some(x) => (x.trim_end().to_string(), true),
            None => (text.clone(), false),
        };
        let nullable = nullable.or(match base.as_str() {
            "dynamic" | "Null" => Some(true),
            "void" | "Never" => None,
            _ => Some(q),
        });
        let mut t = TypeRef {
            text,
            origin: Origin::Unknown,
            target: None,
            args: vec![],
            nullable,
        };
        if base.starts_with('(') || base.contains(" Function") || base.starts_with("Function(") {
            return t;
        }
        let (name, args) = match (base.find('<'), base.ends_with('>')) {
            (Some(i), true) => (&base[..i], split_top(&base[i + 1..base.len() - 1])),
            _ => (base.as_str(), vec![]),
        };
        t.args = args.iter().map(|a| self.type_ref(a, None)).collect();
        if let Some(id) = self.names.get(name) {
            t.origin = Origin::Internal;
            t.target = Some(id.clone());
        } else if let Some(libs) = self.libs.get(name)
            && let Some(origin) = origin_of(libs, &self.package)
        {
            t.origin = origin;
            if origin == Origin::External {
                t.target = Some(format!("{}#{}", libs[0], name));
            }
        } else if BUILTINS.contains(&name) {
            t.origin = Origin::Builtin;
        }
        t
    }
}

/// Origin of a type from the libraries that declare it: `dart:` is a builtin, the package's own
/// libraries are internal, any other package is a dependency. A name declared by more than one
/// library is not classified.
fn origin_of(libs: &[String], package: &str) -> Option<Origin> {
    let [lib] = libs else { return None };
    if lib.starts_with("dart:") {
        Some(Origin::Builtin)
    } else if lib.starts_with(&format!("package:{package}/")) {
        Some(Origin::Internal)
    } else if lib.starts_with("package:") {
        Some(Origin::External)
    } else {
        None
    }
}

/// The comma-separated parts of a type argument list, at the top level of its brackets.
fn split_top(inner: &str) -> Vec<String> {
    let (mut out, mut depth, mut cur) = (vec![], 0i32, String::new());
    for c in inner.chars() {
        match c {
            '<' | '(' | '{' | '[' => depth += 1,
            '>' | ')' | '}' | ']' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}
