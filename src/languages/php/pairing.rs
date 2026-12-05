//! The pairing key of PHP: class, function and method names are read without case, while constant
//! and property names are case-sensitive.

use std::borrow::Cow;

/// The key two PHP qualified names must share to name one symbol. A class or function name is
/// lowercase in the key, and so is the class part of a member and a method name. A constant or a
/// property keeps its case, as PHP reads those names as written.
pub(crate) fn pairing_key(qualified: &str) -> Cow<'_, str> {
    let key = match qualified.split_once("::") {
        None => qualified.to_ascii_lowercase(),
        Some((class, member)) => {
            format!("{}::{}", class.to_ascii_lowercase(), member_key(member))
        }
    };
    Cow::Owned(key)
}

/// The key of a member name: a method name, which ends in its parentheses, is lowercase, while a
/// property (with its `$`) and a constant keep their case.
fn member_key(member: &str) -> String {
    if member.starts_with('$') || !member.ends_with("()") {
        member.to_string()
    } else {
        member.to_ascii_lowercase()
    }
}

/// The unit tests of this module.
#[cfg(test)]
#[path = "pairing.test.rs"]
mod tests;
