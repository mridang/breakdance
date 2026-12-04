//! The class records the Java adapter builds from javadoc HTML: types, members and parameters.

mod members;
mod types;

pub(crate) use members::{JMember, JParam};
pub(crate) use types::{JType, JTypeParam};
