//! The constant values a build's `constant-values.html` lists, keyed by `pkg.Type.NAME`.

use super::constant_value::ConstantValue;
use std::collections::BTreeMap;

/// Constant values by their id (`pkg.Type.NAME`).
#[derive(Default)]
pub(crate) struct Constants(BTreeMap<String, ConstantValue>);

impl Constants {
    pub(crate) fn insert(&mut self, id: String, value: ConstantValue) {
        self.0.insert(id, value);
    }

    /// The value of the constant with the id, when the constants page lists it.
    pub(crate) fn get(&self, id: &str) -> Option<&ConstantValue> {
        self.0.get(id)
    }
}
