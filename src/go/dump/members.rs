//! Dump records for named parameters, function signatures and functions and methods.

/// A named parameter, result or type parameter, with its type text.
#[derive(Default)]
pub struct NamedSpec {
    pub name: String,
    pub ty: String,
}

/// A function signature in a dump: its type parameters, parameters, results and variadic flag.
#[derive(Default)]
pub struct SignatureSpec {
    pub type_params: Vec<NamedSpec>,
    pub params: Vec<NamedSpec>,
    pub results: Vec<NamedSpec>,
    pub variadic: bool,
}

/// A function or method in a dump, with its receiver, signature and documentation.
pub struct FuncSpec {
    pub name: String,
    pub recv: String,
    pub ptr_recv: bool,
    pub sig: SignatureSpec,
    pub deprecated: String,
    pub doc: String,
    pub visibility: String,
}
