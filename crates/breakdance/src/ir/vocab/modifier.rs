use super::UnknownWord;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

string_enum! {
    /// Normalised modifier, one row per modifier on a symbol. Java's `javax.lang.model`
    /// names in lower case, plus the cross-language words the IR needs.
    pub enum Modifier {
        Abstract = "abstract",
        Static = "static",
        Final = "final",
        Sealed = "sealed",
        NonSealed = "non_sealed",
        Default = "default",
        Async = "async",
        Virtual = "virtual",
        Override = "override",
        Readonly = "readonly",
    }
}
