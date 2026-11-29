use super::UnknownWord;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

string_enum! {
    /// How a parameter receives its argument. Whether it has a default is a separate column.
    pub enum ParamKind {
        PositionalOnly = "positional_only",
        PositionalOrKeyword = "positional_or_keyword",
        KeywordOnly = "keyword_only",
        VarPositional = "var_positional",
        VarKeyword = "var_keyword",
    }
}
