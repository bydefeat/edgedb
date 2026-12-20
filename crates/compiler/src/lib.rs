//! Semantic compiler: resolves names and operators, inserts implicit casts and
//! infers the type and cardinality of every expression, producing typed IR.
//!
//! Operator signatures follow Gel v7.1 `edb/lib/std/25-numoperators.edgeql`
//! for the supported subset (e.g. `int64 / int64 -> float64`).

pub mod ir;

use ScalarType::{Bool, Float64, Int64, Str};
use edgedb_common::{Cardinality, Diagnostic, ErrorKind, ScalarType, Span, Value};
use edgeql::ast::{self, BinaryOp, ExprKind, UnaryOp};
use ir::{Expr, Kind, Query};

/// Compile one parsed statement into a typed query.
pub fn compile(stmt: &ast::Stmt) -> Result<Query, Diagnostic> {
    let ast::Stmt::Select { expr, .. } = stmt;
    Ok(Query {
        expr: compile_expr(expr)?,
    })
}

fn type_err(msg: String, span: Span) -> Diagnostic {
    Diagnostic::new(ErrorKind::Type, msg, span)
}

fn is_numeric(t: ScalarType) -> bool {
    matches!(t, Int64 | Float64)
}

/// Implicitly cast `e` to `target` (only `int64 -> float64` is implicit).
fn coerce(e: Expr, target: ScalarType) -> Expr {
    if e.ty == Int64 && target == Float64 {
        Expr {
            ty: Float64,
            card: e.card,
            span: e.span,
            kind: Kind::IntToFloat(Box::new(e)),
        }
    } else {
        e
    }
}

/// Untyped `{}` is only allowed directly under a cast, which supplies its type.
fn compile_expr(e: &ast::Expr) -> Result<Expr, Diagnostic> {
    let lit = |v: Value| Expr {
        ty: v.ty(),
        card: Cardinality::One,
        span: e.span,
        kind: Kind::Literal(v),
    };
    Ok(match &e.kind {
        ExprKind::Int(v) => lit(Value::Int64(*v)),
        ExprKind::Float(v) => lit(Value::Float64(*v)),
        ExprKind::Str(v) => lit(Value::Str(v.clone())),
        ExprKind::Bool(v) => lit(Value::Bool(*v)),
        ExprKind::Name(name) => {
            return Err(Diagnostic::new(
                ErrorKind::InvalidReference,
                format!("object type or alias 'default::{name}' does not exist"),
                e.span,
            ));
        }
        ExprKind::Set(items) if items.is_empty() => {
            return Err(Diagnostic::new(
                ErrorKind::Unsupported,
                "an untyped empty set is not supported yet; cast it, e.g. <int64>{}",
                e.span,
            ));
        }
        ExprKind::Set(items) => {
            let items = items
                .iter()
                .map(compile_expr)
                .collect::<Result<Vec<_>, _>>()?;
            let first = items[0].ty;
            let ty = if items.iter().all(|i| i.ty == first) {
                first
            } else if items.iter().all(|i| is_numeric(i.ty)) {
                Float64
            } else {
                let bad = items.iter().find(|i| i.ty != first).unwrap_or(&items[0]);
                return Err(type_err(
                    format!(
                        "set constructor has arguments of incompatible types {first} and {}",
                        bad.ty
                    ),
                    e.span,
                ));
            };
            let card = items
                .iter()
                .map(|i| i.card)
                .reduce(Cardinality::union)
                .unwrap_or(Cardinality::Empty);
            Expr {
                ty,
                card,
                span: e.span,
                kind: Kind::Set(items.into_iter().map(|i| coerce(i, ty)).collect()),
            }
        }
        ExprKind::Cast(target, operand) => {
            let ty = ScalarType::from_name(&target.name).ok_or_else(|| {
                Diagnostic::new(
                    ErrorKind::InvalidReference,
                    format!("type '{}' does not exist", target.name),
                    target.span,
                )
            })?;
            if matches!(&operand.kind, ExprKind::Set(items) if items.is_empty()) {
                return Ok(Expr {
                    ty,
                    card: Cardinality::Empty,
                    span: e.span,
                    kind: Kind::Set(Vec::new()),
                });
            }
            let inner = compile_expr(operand)?;
            match (inner.ty, ty) {
                (a, b) if a == b => inner,
                (Int64, Float64) => coerce(inner, Float64),
                (a, b) => {
                    return Err(Diagnostic::new(
                        ErrorKind::Unsupported,
                        format!("casting {a} to {b} is not supported yet"),
                        e.span,
                    ));
                }
            }
        }
        ExprKind::Unary(op, operand) => {
            let inner = compile_expr(operand)?;
            let ok = match op {
                UnaryOp::Neg => is_numeric(inner.ty),
                UnaryOp::Not => inner.ty == Bool,
            };
            if !ok {
                let sym = if *op == UnaryOp::Neg { "-" } else { "not" };
                return Err(type_err(
                    format!(
                        "operator '{sym}' cannot be applied to operand of type '{}'",
                        inner.ty
                    ),
                    e.span,
                ));
            }
            Expr {
                ty: inner.ty,
                card: inner.card,
                span: e.span,
                kind: Kind::Unary(*op, Box::new(inner)),
            }
        }
        ExprKind::Binary(op, l, r) => {
            let (l, r) = (compile_expr(l)?, compile_expr(r)?);
            let (operand, result) = resolve_binary(*op, l.ty, r.ty).ok_or_else(|| {
                type_err(
                    format!(
                        "operator '{}' cannot be applied to operands of type '{}' and '{}'",
                        op.symbol(),
                        l.ty,
                        r.ty
                    ),
                    e.span,
                )
            })?;
            Expr {
                ty: result,
                card: l.card.product(r.card),
                span: e.span,
                kind: Kind::Binary(
                    *op,
                    Box::new(coerce(l, operand)),
                    Box::new(coerce(r, operand)),
                ),
            }
        }
    })
}

/// Returns `(operand type after implicit casts, result type)`.
fn resolve_binary(op: BinaryOp, l: ScalarType, r: ScalarType) -> Option<(ScalarType, ScalarType)> {
    let numeric = || match (l, r) {
        (Int64, Int64) => Some(Int64),
        _ if is_numeric(l) && is_numeric(r) => Some(Float64),
        _ => None,
    };
    match op {
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::FloorDiv | BinaryOp::Mod => {
            numeric().map(|t| (t, t))
        }
        BinaryOp::Div => numeric().map(|_| (Float64, Float64)),
        BinaryOp::Concat => (l == Str && r == Str).then_some((Str, Str)),
        BinaryOp::And | BinaryOp::Or => (l == Bool && r == Bool).then_some((Bool, Bool)),
        BinaryOp::Eq | BinaryOp::NotEq => match numeric() {
            Some(t) => Some((t, Bool)),
            None => (l == r).then_some((l, Bool)),
        },
        // shortcut: str ordering omitted until collation semantics are pinned down.
        BinaryOp::Lt | BinaryOp::Gt | BinaryOp::LtEq | BinaryOp::GtEq => match numeric() {
            Some(t) => Some((t, Bool)),
            None => (l == Bool && r == Bool).then_some((Bool, Bool)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Cardinality::*;

    fn typed(src: &str) -> Result<(ScalarType, Cardinality), Diagnostic> {
        let stmt = &edgeql::parse(src)?[0];
        compile(stmt).map(|q| (q.expr.ty, q.expr.card))
    }

    #[test]
    fn infers_types_and_cardinality() {
        assert_eq!(typed("select 1 + 2").unwrap(), (Int64, One));
        assert_eq!(typed("select 1 / 2").unwrap(), (Float64, One));
        assert_eq!(typed("select 1 + 2.5").unwrap(), (Float64, One));
        assert_eq!(typed("select 7 // 2").unwrap(), (Int64, One));
        assert_eq!(typed("select 'a' ++ 'b'").unwrap(), (Str, One));
        assert_eq!(typed("select 1 < 2.0").unwrap(), (Bool, One));
        assert_eq!(typed("select {1, 2}").unwrap(), (Int64, AtLeastOne));
        assert_eq!(typed("select {1, 2.5}").unwrap(), (Float64, AtLeastOne));
        assert_eq!(typed("select {1, 2} * 10").unwrap(), (Int64, AtLeastOne));
        assert_eq!(typed("select <int64>{}").unwrap(), (Int64, Empty));
        assert_eq!(typed("select 1 + <int64>{}").unwrap(), (Int64, Empty));
        assert_eq!(typed("select {1, <int64>{}}").unwrap(), (Int64, One));
        assert_eq!(typed("select <float64>1").unwrap(), (Float64, One));
    }

    #[test]
    fn rejects_ill_typed_queries() {
        for (src, kind, msg) in [
            (
                "select 1 + 'a'",
                ErrorKind::Type,
                "operator '+' cannot be applied",
            ),
            ("select 'a' ++ 1", ErrorKind::Type, "'++'"),
            ("select not 1", ErrorKind::Type, "operator 'not'"),
            ("select -true", ErrorKind::Type, "operator '-'"),
            ("select 1 and true", ErrorKind::Type, "'and'"),
            ("select 1 = 'a'", ErrorKind::Type, "'='"),
            ("select {1, 'a'}", ErrorKind::Type, "incompatible"),
            ("select 'a' < 'b'", ErrorKind::Type, "'<'"),
            ("select foo", ErrorKind::InvalidReference, "default::foo"),
            ("select <foo>1", ErrorKind::InvalidReference, "type 'foo'"),
            ("select <str>1", ErrorKind::Unsupported, "casting"),
            ("select {}", ErrorKind::Unsupported, "empty set"),
        ] {
            let err = typed(src).unwrap_err();
            assert_eq!(err.kind, kind, "{src}");
            assert!(err.message.contains(msg), "{src}: {}", err.message);
        }
    }

    #[test]
    fn type_error_span_points_at_operator_expression() {
        let src = "select 1 + (2 + 'x')";
        let err = typed(src).unwrap_err();
        assert_eq!(&src[err.span.start..err.span.end], "(2 + 'x')");
    }
}
