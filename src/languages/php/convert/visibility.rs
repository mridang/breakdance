//! The model visibility of a member, from its PHP visibility word.

use crate::model::*;

impl Visibility {
    /// Maps a PHP visibility word to the model visibility; an unknown word (such as the empty word
    /// of a namespace-level function) is unknown.
    pub(crate) fn from_php(word: &str) -> Visibility {
        match word {
            "public" => Visibility::Public,
            "protected" => Visibility::Protected,
            "private" => Visibility::Private,
            _ => Visibility::Unknown,
        }
    }
}
