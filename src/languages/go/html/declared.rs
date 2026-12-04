//! The declarations of one package, gathered from its page objects: types, functions, values and
//! the warnings for anything that could not be read.

use super::go_sig::GoSig;
use super::visibility::Visibility;
use crate::base::html::Entry;
use crate::languages::go::dump::{FuncSpec, TypeSpec, ValueSpec};

/// The declarations read from one page, with the warnings for anything that could not be read.
#[derive(Default)]
pub struct Declared {
    pub types: Vec<TypeSpec>,
    pub funcs: Vec<FuncSpec>,
    pub values: Vec<ValueSpec>,
    pub warnings: Vec<String>,
    /// Methods read so far, each with the name of its receiver type, until they are attached.
    pub(super) methods: Vec<(String, FuncSpec)>,
}

impl Declared {
    /// Reads every object into a type, function or value, then attaches the methods to their
    /// receiver types.
    pub fn collect(objects: Vec<Entry<GoSig>>, path: &str, vis: Visibility) -> Self {
        let mut declared = Self::default();
        for object in objects {
            declared.read(object, path, vis);
        }
        declared.attach_methods();
        declared
    }

    /// Adds each method to the type of its receiver, warning for receivers not on the page.
    fn attach_methods(&mut self) {
        for (owner, m) in std::mem::take(&mut self.methods) {
            match self.types.iter_mut().find(|t| t.name == owner) {
                Some(t) => t.methods.push(m),
                None => self.warnings.push(format!(
                    "method {}: receiver type {owner} not on page",
                    m.name
                )),
            }
        }
    }
}
