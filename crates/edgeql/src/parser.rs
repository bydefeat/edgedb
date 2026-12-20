//! Precedence-climbing parser. Levels mirror Gel v7.1 `precedence.py`:
//! `or` < `and` < `not` < comparisons (non-associative) < `+ - ++`
//! < `* / // %` < unary minus < type cast.

use crate::ast::{BinaryOp, Expr, ExprKind, Stmt, TypeName, UnaryOp};
use crate::lexer::{Tok, Token, tokenize};
use edgedb_common::{Diagnostic, ErrorKind, Span};

const P_OR: u8 = 1;
const P_AND: u8 = 2;
const P_NOT: u8 = 3;
const P_CMP: u8 = 4;
const P_ADD: u8 = 5;
const P_MUL: u8 = 6;
const P_UMINUS: u8 = 7;
const P_CAST: u8 = 8;

/// Bounds recursion so hostile input yields a diagnostic, not a stack overflow.
const MAX_DEPTH: usize = 128;

/// Parse a script: statements separated by `;` (the final `;` is optional).
pub fn parse(src: &str) -> Result<Vec<Stmt>, Diagnostic> {
    let mut p = Parser {
        toks: tokenize(src)?,
        pos: 0,
        depth: 0,
    };
    let mut stmts = Vec::new();
    while p.peek() != &Tok::Eof {
        stmts.push(p.stmt()?);
        if !p.eat_punct(";") && p.peek() != &Tok::Eof {
            return Err(p.unexpected("';' or end of input"));
        }
    }
    Ok(stmts)
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    depth: usize,
}

fn infix(tok: &Tok) -> Option<(BinaryOp, u8)> {
    Some(match tok {
        Tok::Keyword("or") => (BinaryOp::Or, P_OR),
        Tok::Keyword("and") => (BinaryOp::And, P_AND),
        Tok::Punct(p) => match *p {
            "=" => (BinaryOp::Eq, P_CMP),
            "!=" => (BinaryOp::NotEq, P_CMP),
            "<" => (BinaryOp::Lt, P_CMP),
            ">" => (BinaryOp::Gt, P_CMP),
            "<=" => (BinaryOp::LtEq, P_CMP),
            ">=" => (BinaryOp::GtEq, P_CMP),
            "+" => (BinaryOp::Add, P_ADD),
            "-" => (BinaryOp::Sub, P_ADD),
            "++" => (BinaryOp::Concat, P_ADD),
            "*" => (BinaryOp::Mul, P_MUL),
            "/" => (BinaryOp::Div, P_MUL),
            "//" => (BinaryOp::FloorDiv, P_MUL),
            "%" => (BinaryOp::Mod, P_MUL),
            _ => return None,
        },
        _ => return None,
    })
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn span(&self) -> Span {
        self.toks[self.pos].span
    }

    fn bump(&mut self) -> Token {
        let t = self.toks[self.pos].clone();
        if t.tok != Tok::Eof {
            self.pos += 1;
        }
        t
    }

    fn eat_punct(&mut self, p: &str) -> bool {
        let hit = matches!(self.peek(), Tok::Punct(q) if *q == p);
        if hit {
            self.pos += 1;
        }
        hit
    }

    fn expect_punct(&mut self, p: &str) -> Result<Span, Diagnostic> {
        let span = self.span();
        if self.eat_punct(p) {
            Ok(span)
        } else {
            Err(self.unexpected(&format!("'{p}'")))
        }
    }

    fn unexpected(&self, expected: &str) -> Diagnostic {
        let found = match self.peek() {
            Tok::Eof => "end of input".to_owned(),
            Tok::Int(t) | Tok::Float(t) => format!("'{t}'"),
            Tok::Str(_) => "a string literal".to_owned(),
            Tok::Ident(t) => format!("'{t}'"),
            Tok::Keyword(t) | Tok::Punct(t) => format!("'{t}'"),
        };
        Diagnostic::new(
            ErrorKind::Syntax,
            format!("expected {expected}, found {found}"),
            self.span(),
        )
    }

    fn stmt(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.span();
        if self.peek() != &Tok::Keyword("select") {
            return Err(Diagnostic::new(
                ErrorKind::Syntax,
                "expected a statement; only 'select' is supported",
                start,
            ));
        }
        self.bump();
        let expr = self.expr(0)?;
        let span = start.to(expr.span);
        Ok(Stmt::Select { expr, span })
    }

    fn expr(&mut self, min_prec: u8) -> Result<Expr, Diagnostic> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Diagnostic::new(
                ErrorKind::Syntax,
                "expression is nested too deeply",
                self.span(),
            ));
        }
        let result = self.expr_inner(min_prec);
        self.depth -= 1;
        result
    }

    fn expr_inner(&mut self, min_prec: u8) -> Result<Expr, Diagnostic> {
        let mut lhs = self.prefix()?;
        while let Some((op, prec)) = infix(self.peek()) {
            if prec < min_prec {
                break;
            }
            self.bump();
            let rhs = self.expr(prec + 1)?;
            let span = lhs.span.to(rhs.span);
            lhs = Expr {
                kind: ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)),
                span,
            };
            if prec == P_CMP && matches!(infix(self.peek()), Some((_, P_CMP))) {
                return Err(Diagnostic::new(
                    ErrorKind::Syntax,
                    "comparison operators are non-associative; add parentheses",
                    self.span(),
                ));
            }
        }
        Ok(lhs)
    }

    fn unary(&mut self, op: UnaryOp, prec: u8, start: Span) -> Result<Expr, Diagnostic> {
        let operand = self.expr(prec + 1)?;
        Ok(Expr {
            span: start.to(operand.span),
            kind: ExprKind::Unary(op, Box::new(operand)),
        })
    }

    fn prefix(&mut self) -> Result<Expr, Diagnostic> {
        let Token { tok, span } = self.bump();
        let lit = |kind| Ok(Expr { kind, span });
        match tok {
            Tok::Int(text) => match text.parse::<i64>() {
                Ok(v) => lit(ExprKind::Int(v)),
                Err(_) => Err(Diagnostic::new(
                    ErrorKind::NumericOutOfRange,
                    "integer literal is out of range for std::int64",
                    span,
                )),
            },
            Tok::Float(text) => match text.parse::<f64>() {
                Ok(v) if v.is_finite() => lit(ExprKind::Float(v)),
                _ => Err(Diagnostic::new(
                    ErrorKind::NumericOutOfRange,
                    "float literal is out of range for std::float64",
                    span,
                )),
            },
            Tok::Str(s) => lit(ExprKind::Str(s)),
            Tok::Keyword("true") => lit(ExprKind::Bool(true)),
            Tok::Keyword("false") => lit(ExprKind::Bool(false)),
            Tok::Keyword("not") => self.unary(UnaryOp::Not, P_NOT, span),
            Tok::Punct("-") => self.unary(UnaryOp::Neg, P_UMINUS, span),
            Tok::Punct("(") => {
                let inner = self.expr(0)?;
                if matches!(self.peek(), Tok::Punct(",")) {
                    return Err(Diagnostic::new(
                        ErrorKind::Unsupported,
                        "tuples are not supported yet",
                        self.span(),
                    ));
                }
                let end = self.expect_punct(")")?;
                Ok(Expr {
                    kind: inner.kind,
                    span: span.to(end),
                })
            }
            Tok::Punct("{") => {
                let mut items = Vec::new();
                loop {
                    if let Tok::Punct("}") = self.peek() {
                        break;
                    }
                    items.push(self.expr(0)?);
                    if !self.eat_punct(",") {
                        break;
                    }
                }
                let end = self.expect_punct("}")?;
                lit(ExprKind::Set(items)).map(|e: Expr| Expr {
                    span: span.to(end),
                    ..e
                })
            }
            Tok::Punct("<") => {
                let ty = self.type_name()?;
                self.expect_punct(">")?;
                let operand = self.expr(P_CAST)?;
                Ok(Expr {
                    span: span.to(operand.span),
                    kind: ExprKind::Cast(ty, Box::new(operand)),
                })
            }
            Tok::Ident(name) => {
                if matches!(self.peek(), Tok::Punct("(")) {
                    return Err(Diagnostic::new(
                        ErrorKind::Unsupported,
                        "function calls are not supported yet",
                        span,
                    ));
                }
                lit(ExprKind::Name(name))
            }
            _ => {
                self.pos -= usize::from(tok != Tok::Eof);
                Err(self.unexpected("an expression"))
            }
        }
    }

    fn type_name(&mut self) -> Result<TypeName, Diagnostic> {
        let mut name = String::new();
        let mut span = self.span();
        loop {
            let Tok::Ident(part) = self.peek() else {
                return Err(self.unexpected("a type name"));
            };
            name.push_str(part);
            span = span.to(self.bump().span);
            if !self.eat_punct("::") {
                return Ok(TypeName { name, span });
            }
            name.push_str("::");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render an expression fully parenthesized, to assert grouping.
    fn show(e: &Expr) -> String {
        match &e.kind {
            ExprKind::Int(v) => v.to_string(),
            ExprKind::Float(v) => format!("{v:?}"),
            ExprKind::Str(s) => format!("'{s}'"),
            ExprKind::Bool(b) => b.to_string(),
            ExprKind::Name(n) => n.clone(),
            ExprKind::Set(items) => {
                let parts: Vec<_> = items.iter().map(show).collect();
                format!("{{{}}}", parts.join(", "))
            }
            ExprKind::Unary(UnaryOp::Neg, x) => format!("(-{})", show(x)),
            ExprKind::Unary(UnaryOp::Not, x) => format!("(not {})", show(x)),
            ExprKind::Binary(op, l, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
            ExprKind::Cast(t, x) => format!("(<{}>{})", t.name, show(x)),
        }
    }

    fn one(src: &str) -> String {
        let stmts = parse(src).unwrap();
        assert_eq!(stmts.len(), 1);
        let Stmt::Select { expr, .. } = &stmts[0];
        show(expr)
    }

    #[test]
    fn precedence_and_grouping() {
        assert_eq!(one("select 1 + 2 * 3;"), "(1 + (2 * 3))");
        assert_eq!(one("select 1 - 2 - 3"), "((1 - 2) - 3)");
        assert_eq!(one("select -1 * 2"), "((-1) * 2)");
        assert_eq!(one("select not 1 = 2 and true"), "((not (1 = 2)) and true)");
        assert_eq!(one("select a or b and c"), "(a or (b and c))");
        assert_eq!(one("select <float64>-1 + 2"), "((<float64>(-1)) + 2)");
        assert_eq!(one("select <std::int64>{}"), "(<std::int64>{})");
        assert_eq!(one("select {1, (2), 3,}"), "{1, 2, 3}");
        assert_eq!(one("select 'a' ++ 'b' = 'ab'"), "(('a' ++ 'b') = 'ab')");
    }

    #[test]
    fn spans_cover_source() {
        let src = "select (1 + 2) * 3";
        let Stmt::Select { expr, span } = &parse(src).unwrap()[0];
        assert_eq!(&src[expr.span.start..expr.span.end], "(1 + 2) * 3");
        assert_eq!((span.start, span.end), (0, src.len()));
    }

    #[test]
    fn scripts() {
        assert_eq!(parse("").unwrap().len(), 0);
        assert_eq!(parse("select 1; select 2;").unwrap().len(), 2);
    }

    #[test]
    fn syntax_errors() {
        for (src, kind, msg) in [
            ("select", ErrorKind::Syntax, "expected an expression"),
            ("select 1 +", ErrorKind::Syntax, "expected an expression"),
            ("select (1", ErrorKind::Syntax, "expected ')'"),
            ("select 1 2", ErrorKind::Syntax, "expected ';'"),
            ("select 1 < 2 < 3", ErrorKind::Syntax, "non-associative"),
            ("insert Foo", ErrorKind::Syntax, "only 'select'"),
            ("select (1, 2)", ErrorKind::Unsupported, "tuples"),
            ("select count(1)", ErrorKind::Unsupported, "function"),
            ("select <1>2", ErrorKind::Syntax, "type name"),
            (
                "select 9223372036854775808",
                ErrorKind::NumericOutOfRange,
                "int64",
            ),
        ] {
            let err = parse(src).unwrap_err();
            assert_eq!(err.kind, kind, "{src}");
            assert!(err.message.contains(msg), "{src}: {}", err.message);
        }
    }

    #[test]
    fn deep_nesting_is_rejected_not_overflowed() {
        let src = format!("select {}1{}", "(".repeat(10_000), ")".repeat(10_000));
        assert!(parse(&src).unwrap_err().message.contains("too deeply"));
        let src = format!("select {}1", "-".repeat(10_000));
        assert!(parse(&src).unwrap_err().message.contains("too deeply"));
    }
}
