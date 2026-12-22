//! The facts that only the Java rules read: how far a symbol reaches, which members a type has
//! once inheritance is followed the way japicmp follows it (JLS 13.4), and what the rules ask of
//! a change. Everything else comes from the shared rules core.

pub(crate) mod api;
pub(crate) mod compat;
pub(crate) mod inheritance;
pub(crate) mod jdk;
pub(crate) mod member;
