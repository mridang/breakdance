use super::RawInput;
use crate::adapters::InputFormat;

/// Snapshot-level extras: the scalar top-level keys of each JSON input (the format marker,
/// versions, names), which have no symbol to hang on. With several inputs the key is
/// prefixed by the input's position. Keys of nested content stay in the raw blob.
pub(super) fn top_level_scalars(
    format: InputFormat,
    inputs: &[RawInput],
) -> Vec<(String, serde_json::Value)> {
    let mut out = Vec::new();
    if format != InputFormat::Json {
        return out;
    }
    for (i, input) in inputs.iter().enumerate() {
        let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(&input.bytes) else {
            continue;
        };
        for (k, v) in map {
            if v.is_array() || v.is_object() || v.is_null() {
                continue;
            }
            let key = if inputs.len() == 1 {
                k
            } else {
                format!("{i}.{k}")
            };
            out.push((key, v));
        }
    }
    out
}
