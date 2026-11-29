//! Availability: the deprecation a symbol carries and the version strings it reports.

use crate::model::Deprecation;
use serde_json::Value;

/// A version written as `major`, `minor` and `patch` fields, with the minor and patch parts only
/// when they are present.
pub(crate) fn version(v: &Value) -> Option<String> {
    let major = v.get("major")?.as_u64()?;
    let mut out = major.to_string();
    for k in ["minor", "patch"] {
        if let Some(x) = v.get(k).and_then(Value::as_u64) {
            out.push_str(&format!(".{x}"));
        }
    }
    Some(out)
}

/// The deprecation an availability list implies, or `None` when no entry deprecates or obsoletes.
///
/// An entry deprecates when it is unconditionally deprecated or has a deprecated version, and
/// obsoletes when it has an `obsoleted` field, which marks it for removal. Several entries merge
/// into one, keeping the first message and version.
pub(crate) fn deprecation(avail: &[Value]) -> Option<Deprecation> {
    let mut found: Option<Deprecation> = None;
    for a in avail {
        let uncond = a
            .get("isUnconditionallyDeprecated")
            .and_then(Value::as_bool)
            == Some(true);
        let dep = a.get("deprecated").and_then(version);
        let obs = a.get("obsoleted").is_some();
        if !uncond && dep.is_none() && !obs {
            continue;
        }
        let d = entry(a, dep, obs);
        match &mut found {
            None => found = Some(d),
            Some(f) => {
                f.for_removal |= d.for_removal;
                if f.message.is_none() {
                    f.message = d.message;
                }
                if f.since.is_none() {
                    f.since = d.since;
                }
            }
        }
    }
    found
}

/// One availability entry as a deprecation. The version carries the domain when it is not `*`, and
/// a `renamed` entry without a message reads `renamed to <name>`.
fn entry(a: &Value, dep: Option<String>, obs: bool) -> Deprecation {
    let domain = a.get("domain").and_then(Value::as_str).unwrap_or("*");
    let since = dep.map(|v| {
        if domain == "*" {
            v
        } else {
            format!("{domain} {v}")
        }
    });
    let message = a
        .get("message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            a.get("renamed")
                .and_then(Value::as_str)
                .map(|r| format!("renamed to {r}"))
        });
    Deprecation {
        message,
        since,
        for_removal: obs,
    }
}
