//! EdgeQL frontend: lexer, AST and parser for the documented bootstrap subset
//! (see `docs/compatibility.md`). Operator precedence follows Gel v7.1
//! `edb/edgeql/parser/grammar/precedence.py`.

pub mod ast;
pub mod lexer;
mod parser;

pub use parser::parse;
