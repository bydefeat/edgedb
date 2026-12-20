//! Shared primitives: source spans, structured diagnostics, scalar types,
//! runtime values and cardinality ranges.

use std::fmt;

/// Half-open byte range `[start, end)` into the original query text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Smallest span covering both `self` and `other`.
    pub fn to(self, other: Span) -> Span {
        Span::new(self.start.min(other.start), self.end.max(other.end))
    }
}

/// Error categories. Names follow the Gel error hierarchy where one exists,
/// so differential tests can compare categories rather than message text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Syntax,
    Type,
    InvalidReference,
    Unsupported,
    DivisionByZero,
    NumericOutOfRange,
    /// Not a Gel error class: raised when a query exceeds an engine limit.
    ResourceLimit,
}

impl ErrorKind {
    pub fn name(self) -> &'static str {
        match self {
            ErrorKind::Syntax => "EdgeQLSyntaxError",
            ErrorKind::Type => "InvalidTypeError",
            ErrorKind::InvalidReference => "InvalidReferenceError",
            ErrorKind::Unsupported => "UnsupportedFeatureError",
            ErrorKind::DivisionByZero => "DivisionByZeroError",
            ErrorKind::NumericOutOfRange => "NumericOutOfRangeError",
            ErrorKind::ResourceLimit => "ResourceLimitError",
        }
    }
}

/// A structured, span-carrying error. Every user-facing failure in the
/// pipeline is one of these; untrusted input must never cause a panic.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub kind: ErrorKind,
    pub message: String,
    pub span: Span,
}

impl Diagnostic {
    pub fn new(kind: ErrorKind, message: impl Into<String>, span: Span) -> Self {
        Self {
            kind,
            message: message.into(),
            span,
        }
    }

    /// Render as `Kind: message` plus a 1-based `line:column` location and a caret line.
    pub fn render(&self, source: &str) -> String {
        let start = self.span.start.min(source.len());
        let line_start = source[..start].rfind('\n').map_or(0, |i| i + 1);
        let line_end = source[start..]
            .find('\n')
            .map_or(source.len(), |i| start + i);
        let line_no = source[..start].matches('\n').count() + 1;
        let col = source[line_start..start].chars().count() + 1;
        let width = source[start..self.span.end.clamp(start, line_end)]
            .chars()
            .count()
            .max(1);
        format!(
            "{}: {}\n  --> {}:{}\n   | {}\n   | {}{}",
            self.kind.name(),
            self.message,
            line_no,
            col,
            &source[line_start..line_end],
            " ".repeat(col - 1),
            "^".repeat(width)
        )
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.name(), self.message)
    }
}

impl std::error::Error for Diagnostic {}

/// Scalar types supported by the bootstrap subset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScalarType {
    Int64,
    Float64,
    Str,
    Bool,
}

impl ScalarType {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.strip_prefix("std::").unwrap_or(name) {
            "int64" => ScalarType::Int64,
            "float64" => ScalarType::Float64,
            "str" => ScalarType::Str,
            "bool" => ScalarType::Bool,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            ScalarType::Int64 => "std::int64",
            ScalarType::Float64 => "std::float64",
            ScalarType::Str => "std::str",
            ScalarType::Bool => "std::bool",
        }
    }
}

impl fmt::Display for ScalarType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A single runtime value. Absence is an empty set, never a null value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int64(i64),
    Float64(f64),
    Str(String),
    Bool(bool),
}

impl Value {
    pub fn ty(&self) -> ScalarType {
        match self {
            Value::Int64(_) => ScalarType::Int64,
            Value::Float64(_) => ScalarType::Float64,
            Value::Str(_) => ScalarType::Str,
            Value::Bool(_) => ScalarType::Bool,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int64(v) => write!(f, "{v}"),
            // Debug keeps a fractional part (`3.0`), marking the value as float.
            Value::Float64(v) => write!(f, "{v:?}"),
            Value::Str(v) => write!(f, "'{}'", v.replace('\\', "\\\\").replace('\'', "\\'")),
            Value::Bool(v) => write!(f, "{v}"),
        }
    }
}

/// The cardinality range of an expression, inferred statically.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cardinality {
    Empty,
    One,
    AtMostOne,
    AtLeastOne,
    Many,
}

impl Cardinality {
    /// `(lower, upper)` with `upper == 2` meaning "more than one".
    fn bounds(self) -> (u8, u8) {
        match self {
            Cardinality::Empty => (0, 0),
            Cardinality::One => (1, 1),
            Cardinality::AtMostOne => (0, 1),
            Cardinality::AtLeastOne => (1, 2),
            Cardinality::Many => (0, 2),
        }
    }

    fn from_bounds(lower: u8, upper: u8) -> Self {
        match (lower.min(1), upper.min(2)) {
            (_, 0) => Cardinality::Empty,
            (1, 1) => Cardinality::One,
            (0, 1) => Cardinality::AtMostOne,
            (1, _) => Cardinality::AtLeastOne,
            _ => Cardinality::Many,
        }
    }

    /// Cardinality of an element-wise operation over the Cartesian product.
    pub fn product(self, other: Self) -> Self {
        let (l1, u1) = self.bounds();
        let (l2, u2) = other.bounds();
        let upper = if u1 == 0 || u2 == 0 { 0 } else { u1.max(u2) };
        Self::from_bounds(l1 & l2, upper)
    }

    /// Cardinality of a set union (`{a, b}`).
    pub fn union(self, other: Self) -> Self {
        let (l1, u1) = self.bounds();
        let (l2, u2) = other.bounds();
        Self::from_bounds(l1 | l2, u1 + u2)
    }

    /// Whether a set of `n` elements is within this range.
    pub fn admits(self, n: usize) -> bool {
        let (lower, upper) = self.bounds();
        n >= usize::from(lower) && (upper == 2 || n <= usize::from(upper))
    }
}

#[cfg(test)]
mod tests {
    use super::Cardinality::*;
    use super::*;

    #[test]
    fn cardinality_algebra() {
        assert_eq!(One.product(One), One);
        assert_eq!(One.product(AtLeastOne), AtLeastOne);
        assert_eq!(One.product(Empty), Empty);
        assert_eq!(AtMostOne.product(AtLeastOne), Many);
        assert_eq!(One.union(One), AtLeastOne);
        assert_eq!(Empty.union(Empty), Empty);
        assert_eq!(Empty.union(AtMostOne), AtMostOne);
        assert!(AtLeastOne.admits(3) && !AtLeastOne.admits(0));
        assert!(Empty.admits(0) && !One.admits(2));
    }

    #[test]
    fn render_points_at_span() {
        let src = "select\n  1 + 'a';";
        let d = Diagnostic::new(ErrorKind::Type, "bad", Span::new(9, 16));
        let out = d.render(src);
        assert!(out.contains("--> 2:3"), "{out}");
        assert!(out.ends_with("|   ^^^^^^^"), "{out}");
    }
}
