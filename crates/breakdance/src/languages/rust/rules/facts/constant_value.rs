//! Whether a constant has the same value in two versions. rustdoc writes a literal as it is in the
//! source and any other expression as the placeholder `_; // 6u32`, which carries the evaluated
//! value after the comment. A literal and an expression that evaluates to it are the same value.

/// The marker rustdoc writes in place of a value it did not write out.
const PLACEHOLDER: &str = "_; // ";

/// The integer and float suffixes a literal may carry, longest first.
const SUFFIXES: [&str; 14] = [
    "usize", "isize", "u128", "i128", "u16", "i16", "u32", "i32", "u64", "i64", "u8", "i8", "f32",
    "f64",
];

/// Whether the two recorded values are the same value: equal as written, or equal once a
/// placeholder is replaced by the value it carries and a number is written one canonical way.
pub(crate) fn same_value(before: &str, after: &str) -> bool {
    before == after || canonical(before) == canonical(after)
}

/// The value a recorded text stands for: the evaluated value of a placeholder, otherwise the text
/// itself, with a number written one way.
fn canonical(text: &str) -> String {
    let value = text
        .strip_prefix(PLACEHOLDER)
        .map_or(text, |evaluated| evaluated.trim());
    number(value).unwrap_or_else(|| value.to_string())
}

/// The decimal form of an integer literal with no digit separators and no type suffix, or the
/// literal without them when it is a float. None when the text is not a number.
fn number(text: &str) -> Option<String> {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text),
    };
    if !digits.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let digits = digits.replace('_', "");
    let hex = digits.starts_with("0x");
    let bare = SUFFIXES
        .iter()
        .filter(|suffix| !(hex && suffix.starts_with('f')))
        .find_map(|suffix| digits.strip_suffix(suffix))
        .unwrap_or(&digits);
    let parsed = match bare.get(..2) {
        Some("0x") => u128::from_str_radix(&bare[2..], 16).ok(),
        Some("0o") => u128::from_str_radix(&bare[2..], 8).ok(),
        Some("0b") => u128::from_str_radix(&bare[2..], 2).ok(),
        _ => bare.parse::<u128>().ok(),
    };
    match parsed {
        Some(value) => Some(format!("{sign}{value}")),
        None if bare.parse::<f64>().is_ok() => Some(format!("{sign}{bare}")),
        None => None,
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "constant_value.test.rs"]
mod tests;
