//! Findings and their text / JSON rendering.

use serde::Serialize;
use std::fmt::Write;

pub const RULE_DEPENDENCY: &str = "dependency_leak";
pub const RULE_INTERNAL: &str = "internal_leak";

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Finding {
    pub rule: String,
    /// The public-API symbol that exposes the type.
    pub symbol: String,
    pub exposed: String,
    pub origin: String,
    /// Shortest path from `symbol` to the exposed type.
    pub path: Vec<String>,
    /// Policy line that would allow the type (dependency leaks only).
    pub hint: Option<String>,
}

/// One snapshot's result, tagged with the file it came from.
#[derive(Debug, Clone, Serialize)]
pub struct Tagged<'a> {
    pub snapshot: &'a str,
    #[serde(flatten)]
    pub finding: &'a Finding,
}

pub fn text(snapshot: &str, findings: &[Finding]) -> String {
    let mut out = String::new();
    if findings.is_empty() {
        let _ = writeln!(out, "{snapshot}: no findings");
        return out;
    }
    let _ = writeln!(out, "{snapshot}: {} finding(s)", findings.len());
    for f in findings {
        let _ = writeln!(out, "\n{}", f.rule);
        let _ = writeln!(out, "  public symbol: {}", f.symbol);
        let _ = writeln!(out, "  exposed type:  {}", f.exposed);
        let _ = writeln!(out, "  origin:        {}", f.origin);
        let _ = writeln!(out, "  path:          {}", f.path.join(" -> "));
        if let Some(hint) = &f.hint {
            let _ = writeln!(out, "  allow it with: {hint}");
        }
    }
    out
}

pub fn json(results: &[(String, Vec<Finding>)]) -> String {
    let tagged: Vec<Tagged> = results
        .iter()
        .flat_map(|(snapshot, fs)| fs.iter().map(move |finding| Tagged { snapshot, finding }))
        .collect();
    serde_json::to_string_pretty(&tagged).expect("findings serialise")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Finding {
        Finding {
            rule: RULE_DEPENDENCY.into(),
            symbol: "a.B#c()".into(),
            exposed: "dep.Headers".into(),
            origin: "external".into(),
            path: vec!["a.B#c()".into(), "dep.Headers".into()],
            hint: Some("allow_external = [\"dep.*\"]".into()),
        }
    }

    #[test]
    fn text_lists_every_field_and_the_hint() {
        let t = text("s.json", &[sample()]);
        for needle in [
            "s.json: 1 finding(s)",
            "dependency_leak",
            "public symbol: a.B#c()",
            "exposed type:  dep.Headers",
            "origin:        external",
            "a.B#c() -> dep.Headers",
            "allow it with: allow_external = [\"dep.*\"]",
        ] {
            assert!(t.contains(needle), "{needle} missing in {t}");
        }
    }

    #[test]
    fn text_without_findings_says_so() {
        assert_eq!(text("s.json", &[]), "s.json: no findings\n");
    }

    #[test]
    fn json_is_an_array_with_the_snapshot_and_all_fields() {
        let v: serde_json::Value =
            serde_json::from_str(&json(&[("s.json".into(), vec![sample()])])).unwrap();
        let o = &v[0];
        assert_eq!(o["snapshot"], "s.json");
        assert_eq!(o["rule"], "dependency_leak");
        assert_eq!(o["path"][1], "dep.Headers");
        assert_eq!(o["hint"], "allow_external = [\"dep.*\"]");
    }
}
