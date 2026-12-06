use super::UnknownWord;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

string_enum! {
    /// Relation between a symbol and the type it names.
    pub enum RelationKind {
        Extends = "extends",
        Implements = "implements",
        Permits = "permits",
        MixesIn = "mixes_in",
        Embeds = "embeds",
    }
}
