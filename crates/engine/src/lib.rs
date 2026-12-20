//! Native execution engine. Evaluates typed IR directly in Rust; there is no
//! SQL generation and no external database. The [`run`] facade composes the
//! frontend, compiler and executor.

use edgedb_common::{Cardinality, Diagnostic, ErrorKind, ScalarType, Span, Value};
use edgedb_compiler::ir::{Expr, Kind, Query};
use edgeql::ast::{BinaryOp, UnaryOp};
use std::fmt;

/// Upper bound on elements in any intermediate set, so a query built from
/// nested set products cannot exhaust memory.
pub const MAX_SET_LEN: usize = 1 << 20;

/// A typed result set. Element order is deterministic here, but EdgeQL sets
/// are unordered unless `order by` is used, so callers must not rely on it.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryResult {
    pub ty: ScalarType,
    pub card: Cardinality,
    pub values: Vec<Value>,
}

impl fmt::Display for QueryResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<_> = self.values.iter().map(Value::to_string).collect();
        write!(f, "{{{}}}", parts.join(", "))
    }
}

/// Parse, compile and execute every statement in `src`.
pub fn run(src: &str) -> Result<Vec<QueryResult>, Diagnostic> {
    edgeql::parse(src)?
        .iter()
        .map(|stmt| execute(&edgedb_compiler::compile(stmt)?))
        .collect()
}

pub fn execute(query: &Query) -> Result<QueryResult, Diagnostic> {
    let values = eval(&query.expr)?;
    debug_assert!(
        query.expr.card.admits(values.len()),
        "cardinality inference violated"
    );
    Ok(QueryResult {
        ty: query.expr.ty,
        card: query.expr.card,
        values,
    })
}

fn err(kind: ErrorKind, msg: &str, span: Span) -> Diagnostic {
    Diagnostic::new(kind, msg, span)
}

fn eval(e: &Expr) -> Result<Vec<Value>, Diagnostic> {
    match &e.kind {
        Kind::Literal(v) => Ok(vec![v.clone()]),
        Kind::Set(items) => {
            let mut out = Vec::new();
            for item in items {
                out.extend(eval(item)?);
                if out.len() > MAX_SET_LEN {
                    return Err(err(ErrorKind::ResourceLimit, "set is too large", e.span));
                }
            }
            Ok(out)
        }
        Kind::IntToFloat(inner) => Ok(eval(inner)?
            .into_iter()
            .map(|v| match v {
                Value::Int64(i) => Value::Float64(i as f64),
                other => other,
            })
            .collect()),
        Kind::Unary(op, inner) => eval(inner)?
            .into_iter()
            .map(|v| match (op, v) {
                (UnaryOp::Neg, Value::Int64(i)) => {
                    i.checked_neg().map(Value::Int64).ok_or_else(|| {
                        err(
                            ErrorKind::NumericOutOfRange,
                            "std::int64 out of range",
                            e.span,
                        )
                    })
                }
                (UnaryOp::Neg, Value::Float64(f)) => Ok(Value::Float64(-f)),
                (UnaryOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
                _ => unreachable!("compiler guarantees operand types"),
            })
            .collect(),
        Kind::Binary(op, l, r) => {
            let (l, r) = (eval(l)?, eval(r)?);
            if l.len().saturating_mul(r.len()) > MAX_SET_LEN {
                return Err(err(
                    ErrorKind::ResourceLimit,
                    "set product is too large",
                    e.span,
                ));
            }
            let mut out = Vec::with_capacity(l.len() * r.len());
            for a in &l {
                for b in &r {
                    out.push(binary(*op, a, b, e.span)?);
                }
            }
            Ok(out)
        }
    }
}

fn binary(op: BinaryOp, a: &Value, b: &Value, span: Span) -> Result<Value, Diagnostic> {
    use BinaryOp::*;
    use Value::*;
    let range = || {
        err(
            ErrorKind::NumericOutOfRange,
            "std::int64 out of range",
            span,
        )
    };
    let zero = || err(ErrorKind::DivisionByZero, "division by zero", span);
    let out = match (op, a, b) {
        (Add, Int64(x), Int64(y)) => Int64(x.checked_add(*y).ok_or_else(range)?),
        (Sub, Int64(x), Int64(y)) => Int64(x.checked_sub(*y).ok_or_else(range)?),
        (Mul, Int64(x), Int64(y)) => Int64(x.checked_mul(*y).ok_or_else(range)?),
        (FloorDiv, Int64(_), Int64(0)) | (Mod, Int64(_), Int64(0)) => return Err(zero()),
        (FloorDiv, Int64(x), Int64(y)) => {
            let q = x.checked_div(*y).ok_or_else(range)?;
            // Round toward negative infinity, as Gel's `floor(n / d)`.
            Int64(if x % y != 0 && (*x < 0) != (*y < 0) {
                q - 1
            } else {
                q
            })
        }
        (Mod, Int64(x), Int64(y)) => {
            // Result takes the divisor's sign (Gel's floor modulo).
            let m = x.checked_rem(*y).unwrap_or(0);
            Int64(if m != 0 && (m < 0) != (*y < 0) {
                m + y
            } else {
                m
            })
        }
        (Div | FloorDiv | Mod, Float64(_), Float64(y)) if *y == 0.0 => return Err(zero()),
        (Add, Float64(x), Float64(y)) => Float64(x + y),
        (Sub, Float64(x), Float64(y)) => Float64(x - y),
        (Mul, Float64(x), Float64(y)) => Float64(x * y),
        (Div, Float64(x), Float64(y)) => Float64(x / y),
        (FloorDiv, Float64(x), Float64(y)) => Float64((x / y).floor()),
        (Mod, Float64(x), Float64(y)) => Float64(x - y * (x / y).floor()),
        (Concat, Str(x), Str(y)) => Str(format!("{x}{y}")),
        (And, Bool(x), Bool(y)) => Bool(*x && *y),
        (Or, Bool(x), Bool(y)) => Bool(*x || *y),
        (Eq, x, y) => Bool(x == y),
        (NotEq, x, y) => Bool(x != y),
        (Lt | Gt | LtEq | GtEq, x, y) => {
            let ord = match (x, y) {
                (Int64(x), Int64(y)) => x.partial_cmp(y),
                (Float64(x), Float64(y)) => x.partial_cmp(y),
                (Bool(x), Bool(y)) => x.partial_cmp(y),
                _ => unreachable!("compiler guarantees operand types"),
            };
            Bool(ord.is_some_and(|o| match op {
                Lt => o.is_lt(),
                Gt => o.is_gt(),
                LtEq => o.is_le(),
                _ => o.is_ge(),
            }))
        }
        _ => unreachable!("compiler guarantees operand types"),
    };
    // Gel (like PostgreSQL float8) raises on overflow instead of yielding infinity.
    if let Float64(f) = out
        && !f.is_finite()
    {
        return Err(err(
            ErrorKind::NumericOutOfRange,
            "std::float64 out of range",
            span,
        ));
    }
    Ok(out)
}
