use logos::Logos;

use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    kind: TokenKind,
    lexeme: &'a str,
    span: Span,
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

        let lexer_span = lexer.span();
        let lexeme_start = lexer_span.start;
        let lexeme_length = lexer_span.len();

        let span = Span {
            offset: lexeme_start,
            length: lexeme_length,
            column,
            line,
        };

        let lexeme = lexer.slice();

        match token_kind {
            TokenKind::Newline => {
                column = 1;
                line += 1;
            }
            _ => {
                column += lexeme_length as u32;
            }
        }

        tokens.push(Token {
            kind: token_kind,
            span,
            lexeme,
        })
    }

    tokens
}
