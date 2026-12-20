//! Tokenizer for the bootstrap EdgeQL subset.

use edgedb_common::{Diagnostic, ErrorKind, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Int(String),
    Float(String),
    Str(String),
    Ident(String),
    /// Reserved keyword, stored lowercase (keywords are case-insensitive).
    Keyword(&'static str),
    Punct(&'static str),
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

const KEYWORDS: &[&str] = &["select", "true", "false", "and", "or", "not"];

// Longest first, so `//` wins over `/` and `<=` over `<`.
const PUNCT: &[&str] = &[
    "::", "//", "++", "!=", "<=", ">=", "+", "-", "*", "/", "%", "=", "<", ">", "(", ")", "{", "}",
    ",", ";",
];

pub fn tokenize(src: &str) -> Result<Vec<Token>, Diagnostic> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let start = i;
        let tok = if c.is_ascii_digit() {
            let (tok, end) = number(src, start)?;
            i = end;
            tok
        } else if c == b'\'' || c == b'"' {
            let (s, end) = string(src, start)?;
            i = end;
            Tok::Str(s)
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &src[start..i];
            let lower = word.to_ascii_lowercase();
            match KEYWORDS.iter().find(|k| **k == lower) {
                Some(k) => Tok::Keyword(k),
                None => Tok::Ident(word.to_owned()),
            }
        } else if let Some(p) = PUNCT.iter().find(|p| src[i..].starts_with(**p)) {
            i += p.len();
            Tok::Punct(p)
        } else {
            let ch = src[i..].chars().next().unwrap_or('?');
            return Err(Diagnostic::new(
                ErrorKind::Syntax,
                format!("unexpected character {ch:?}"),
                Span::new(i, i + ch.len_utf8()),
            ));
        };
        out.push(Token {
            tok,
            span: Span::new(start, i),
        });
    }
    out.push(Token {
        tok: Tok::Eof,
        span: Span::new(src.len(), src.len()),
    });
    Ok(out)
}

fn number(src: &str, start: usize) -> Result<(Tok, usize), Diagnostic> {
    let b = src.as_bytes();
    let digits = |mut i: usize| {
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        i
    };
    let mut i = digits(start);
    let mut float = false;
    if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
        float = true;
        i = digits(i + 1);
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            float = true;
            i = digits(j);
        }
    }
    if i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
        return Err(Diagnostic::new(
            ErrorKind::Syntax,
            "unsupported numeric literal suffix",
            Span::new(start, i + 1),
        ));
    }
    let text = &src[start..i];
    let int_part = text.split(['.', 'e', 'E']).next().unwrap_or(text);
    if int_part.len() > 1 && int_part.starts_with('0') {
        return Err(Diagnostic::new(
            ErrorKind::Syntax,
            "leading zeros are not allowed in numbers",
            Span::new(start, i),
        ));
    }
    let text = text.to_owned();
    Ok((
        if float {
            Tok::Float(text)
        } else {
            Tok::Int(text)
        },
        i,
    ))
}

fn string(src: &str, start: usize) -> Result<(String, usize), Diagnostic> {
    let quote = src.as_bytes()[start] as char;
    let mut out = String::new();
    let mut chars = src[start + 1..].char_indices();
    while let Some((off, ch)) = chars.next() {
        let pos = start + 1 + off;
        match ch {
            c if c == quote => return Ok((out, pos + 1)),
            '\\' => {
                let esc = chars.next().map(|(_, c)| c);
                out.push(match esc {
                    Some('\\') => '\\',
                    Some('\'') => '\'',
                    Some('"') => '"',
                    Some('n') => '\n',
                    Some('r') => '\r',
                    Some('t') => '\t',
                    _ => {
                        let len = 1 + esc.map_or(0, char::len_utf8);
                        return Err(Diagnostic::new(
                            ErrorKind::Syntax,
                            "unsupported escape sequence in string literal",
                            Span::new(pos, pos + len),
                        ));
                    }
                });
            }
            c => out.push(c),
        }
    }
    Err(Diagnostic::new(
        ErrorKind::Syntax,
        "unterminated string literal",
        Span::new(start, src.len()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Tok> {
        tokenize(src).unwrap().into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn basic_tokens() {
        assert_eq!(
            toks("SELECT 1 // 2.5e3 # comment\n'a\\'b'"),
            vec![
                Tok::Keyword("select"),
                Tok::Int("1".into()),
                Tok::Punct("//"),
                Tok::Float("2.5e3".into()),
                Tok::Str("a'b".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn lexer_errors() {
        for (src, msg) in [
            ("'abc", "unterminated"),
            ("01", "leading zeros"),
            ("1n", "suffix"),
            ("'\\q'", "escape"),
            ("select $", "unexpected character"),
        ] {
            let err = tokenize(src).unwrap_err();
            assert_eq!(err.kind, ErrorKind::Syntax);
            assert!(err.message.contains(msg), "{src}: {}", err.message);
        }
    }
}
