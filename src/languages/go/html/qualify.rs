//! Qualifies the bare type names in a declaration with the package that declares them.

use super::context::Context;
use crate::languages::go::dump::NamedSpec;
use crate::languages::go::predeclared::PREDECLARED;

impl Context<'_> {
    /// Qualifies every bare name in a type text. A name the page links to takes the link's target,
    /// a name in `scope` or a predeclared name stays as it is, and any other name belongs to the
    /// package.
    pub fn qualify(&self, ty: &str, scope: &[String]) -> String {
        let b: Vec<char> = ty.trim().chars().collect();
        let (mut out, mut i) = (String::new(), 0);
        while i < b.len() {
            let c = b[i];
            let start = i;
            if c.is_alphabetic() || c == '_' {
                while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_' || b[i] == '.') {
                    i += 1;
                }
                let run: String = b[start..i].iter().collect();
                let calls = b[i..].iter().find(|c| !c.is_whitespace()) == Some(&'(');
                if calls && !matches!(run.as_str(), "func") {
                    out.push_str(&run);
                } else {
                    out.push_str(&self.qualify_run(&run, scope));
                }
            } else if c.is_ascii_digit() {
                while i < b.len() && b[i].is_alphanumeric() {
                    out.push(b[i]);
                    i += 1;
                }
            } else {
                out.push(c);
                i += 1;
            }
        }
        out
    }

    /// Qualifies the type of every named parameter or result in place.
    pub fn qualify_params(&self, ps: &mut [NamedSpec], scope: &[String]) {
        for p in ps {
            p.ty = self.qualify(&p.ty, scope);
        }
    }

    /// The qualified form of one name run, as `qualify` decides it.
    fn qualify_run(&self, run: &str, scope: &[String]) -> String {
        if let Some(q) = self.links.get(run) {
            q.clone()
        } else if run.contains('.')
            || matches!(run, "func" | "struct" | "interface" | "map" | "chan")
            || PREDECLARED.contains(&run)
            || scope.iter().any(|s| s == run)
        {
            run.to_string()
        } else {
            format!("{}.{run}", self.own)
        }
    }
}
