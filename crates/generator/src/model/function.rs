use crate::model::Type;
use crate::model::Value;

/// A function defined by one clause: `function name (a : A, b) = body`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDefinition {
    pub params: Vec<Parameter>,
    pub body: Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub typ: Option<Type>,
    /// Written as `Regidx(name)`: the name stands for the bits of the register
    pub register: bool,
}
