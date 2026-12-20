//! Typed intermediate representation. Independent of syntax details beyond
//! spans, and of any physical storage. Every node knows its result type and
//! inferred cardinality; operands of a binary node already share one type.

use edgedb_common::{Cardinality, ScalarType, Span, Value};
use edgeql::ast::{BinaryOp, UnaryOp};

#[derive(Debug, Clone, PartialEq)]
pub struct Query {
    pub expr: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: Kind,
    pub ty: ScalarType,
    pub card: Cardinality,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Literal(Value),
    /// Union of the element sets; empty means a typed empty set.
    Set(Vec<Expr>),
    Unary(UnaryOp, Box<Expr>),
    /// Element-wise over the Cartesian product of both operand sets.
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    IntToFloat(Box<Expr>),
}
