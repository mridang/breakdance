//! The facts the Python rules read: the two snapshots of a comparison, their members and member
//! pairs, and the parameters, scopes, containers, bases and return types of their symbols.

mod bases;
mod comparison;
mod container;
mod griffe;
mod member_pair;
mod parameter_change;
mod parameters;
mod report;
mod return_type;
mod scope;
mod side;

pub use comparison::Comparison;
pub use container::Container;
pub use member_pair::MemberPair;
pub use parameter_change::ParameterChange;
pub use report::Report;
pub use return_type::ReturnType;
pub use scope::Scope;
