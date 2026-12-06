use crate::model::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    pub lhs: Value,
    pub rhs: Value,
    /// The guard of the entry. In Sail a guard on the left side applies to one
    /// direction and a guard on the right side to the other one, but both are
    /// stored here as one condition. The parser fails when the sides have
    /// different guards. In the current dump 473 of 2519 entries have the same
    /// guard on both sides, 34 have it on one side only (mostly register and
    /// number helpers) and none has two different guards.
    pub cond: Option<Value>,
}
