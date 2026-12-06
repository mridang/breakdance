//! Parameter fixtures for the PARAMETER_* rule tests: one function with two positional parameters,
//! and one with a parameter list given by the test.

use super::testing::{function, param};
use breakdance::model::ParamKind as Model;
use breakdance::model::*;

pub fn f(params: Vec<breakdance::model::Param>) -> breakdance::model::Symbol {
    function("pkg.f", Kind::Function, "pkg", params, None)
}

pub fn two_positional() -> breakdance::model::Symbol {
    f(vec![
        param("a", Model::Positional, false, None),
        param("b", Model::Positional, false, None),
    ])
}
