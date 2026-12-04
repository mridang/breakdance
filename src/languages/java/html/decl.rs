//! The signature the Java dialect gives each entry: a type or one of its members.

use crate::languages::java::dump::{JMember, JType};

/// The Java signature of an entry: a type, or one of the members nested in it.
pub(crate) enum Decl {
    Type(JType),
    Member(JMember),
}

impl Default for Decl {
    fn default() -> Self {
        Decl::Type(JType::default())
    }
}
