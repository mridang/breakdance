use crate::ir::rule::Finding;
use serde_json::json;

/// One finding as a text line: severity, rule, `file:line` (or `-`), message.
pub(crate) fn finding_text(f: &Finding) -> String {
    let location = match (&f.file, f.line) {
        (Some(file), Some(line)) => format!("{file}:{line}"),
        (Some(file), None) => file.clone(),
        _ => "-".to_string(),
    };
    format!(
        "{}\t{}\t{}\t{}",
        f.severity.as_str(),
        f.rule,
        location,
        f.message
    )
}

pub(crate) fn finding_json(f: &Finding) -> serde_json::Value {
    let mut object = json!({
        "rule": f.rule,
        "severity": f.severity.as_str(),
        "symbol": f.symbol,
        "file": f.file,
        "line": f.line,
        "side": f.side.map(|side| side.as_str()),
        "message": f.message,
    });
    if let Some(map) = object.as_object_mut() {
        map.extend(f.facts.json());
        if let (Some(_), Some(precision)) = (&f.file, f.precision) {
            map.insert("precision".into(), precision.as_str().into());
        }
    }
    object
}
