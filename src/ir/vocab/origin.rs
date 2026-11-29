use super::UnknownWord;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

string_enum! {
    /// Where a type reference's name is declared. Mirrors `model::Origin` word for word.
    pub enum Origin {
        Internal = "internal",
        External = "external",
        Builtin = "builtin",
        TypeParam = "type_param",
        Unknown = "unknown",
    }
}
