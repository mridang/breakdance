//! The package a declaration is read against: the import path it is qualified with, the package's
//! visibility and the links resolved on its page.

use super::links::Links;
use super::visibility::Visibility;

/// The package path, visibility and links that every name in one declaration is read against.
pub struct Context<'a> {
    pub own: &'a str,
    pub vis: Visibility,
    pub links: &'a Links,
}

impl Context<'_> {
    /// The receiver text of the methods of the type `name`, with the type parameters it declares.
    pub fn receiver(&self, name: &str, scope: &[String]) -> String {
        let args = if scope.is_empty() {
            String::new()
        } else {
            format!("[{}]", scope.join(", "))
        };
        format!("{}.{name}{args}", self.own)
    }
}
