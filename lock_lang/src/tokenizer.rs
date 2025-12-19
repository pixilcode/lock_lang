use std::{fmt, ops::Range};

use logos::Logos;

use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'source> {
    pub kind: TokenKind,
    pub lexeme: &'source str,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Logos)]
pub enum TokenKind {
    #[token("L")]
    LKeyword,

    #[token("R")]
    RKeyword,

    #[regex("0|[1-9][0-9]*")]
    Number,

    #[regex(" +")]
    Spaces,

    #[token("\n")]
    Newline,

    #[regex("#[^\\n]*")]
    Comment,

    #[regex(".", priority = 0)]
    Error,

    Eof,
}

pub fn tokenize(str: &'_ str) -> Vec<Token<'_>> {
    let mut lexer = TokenKind::lexer(str);
    let mut tokens = Vec::new();

    let mut column = 1;
    let mut line = 1;

    while let Some(token_kind) = lexer.next() {
        let Ok(token_kind) = token_kind else {
            unreachable!("any error should be caught by the error tokes")
        };

        let span = token_span_from_lexer_span(lexer.span(), line, column);
        let lexeme = lexer.slice();
        let token = Token {
            kind: token_kind,
            span,
            lexeme,
        };
        tokens.push(token);

        match token_kind {
            TokenKind::Newline => {
                column = 1;
                line += 1;
            }
            _ => {
                column += span.length as u32;
            }
        }
    }

    tokens
}

fn token_span_from_lexer_span(
    lexer_span: Range<usize>,
    current_line: u32,
    current_column: u32,
) -> Span {
    let token_offset = lexer_span.start;
    let token_length = lexer_span.len();

    Span {
        offset: token_offset,
        length: token_length,
        line: current_line,
        column: current_column,
    }
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = self.kind;
        let lexeme = self.lexeme;
        let span_line = self.span.line;
        let span_column = self.span.column;

        writeln!(f, "{kind:?}({lexeme:?})[{span_line}:{span_column}]")
    }
}
