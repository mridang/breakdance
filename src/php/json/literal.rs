//! PHP source text of the dump values, used for defaults, constant values and enum case values.

use serde_json::Value;

/// Renders a dump value as PHP source text, as a default or a constant value is shown.
pub(crate) fn php_literal(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'")),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(php_literal).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(o) => format!(
            "[{}]",
            o.iter()
                .map(|(k, v)| format!("'{}' => {}", k, php_literal(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}
