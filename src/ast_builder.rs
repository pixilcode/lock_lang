use std::num;

use crate::{
    ast, cst,
    tokenizer::{Token, TokenKind},
};

#[derive(Debug)]
pub enum ParseError<'source> {
    UnexpectedToken(Token<'source>),
    InvalidNumber(Token<'source>, num::ParseIntError),
    ExpectedNumber(Token<'source>),
}

pub fn build_ast(tree: cst::Tree<'_>) -> Result<ast::Program, Vec<ParseError<'_>>> {
    build_program(tree)
}

fn build_program(tree: cst::Tree<'_>) -> Result<ast::Program, Vec<ParseError<'_>>> {
    match tree.kind {
        cst::TreeKind::Program => {
            let mut statements = vec![];
            let mut errors = vec![];

            for child in tree.children {
                match child {
                    cst::Child::Token(token) => {
                        // skip comments, spaces, newlines, and eofs
                        // everything else is unexpected
                        if !matches!(
                            token.kind,
                            TokenKind::Comment
                                | TokenKind::Spaces
                                | TokenKind::Newline
                                | TokenKind::Eof
                        ) {
                            unreachable!("unexpected token: {token:?}");
                        }
                    }

                    cst::Child::Tree(tree) => match build_statement(tree) {
                        Ok(statement) => statements.push(statement),
                        Err(statement_errors) => errors.push(statement_errors),
                    },
                }
            }

            if errors.is_empty() {
                Ok(ast::Program { statements })
            } else {
                Err(errors)
            }
        }

        cst::TreeKind::ErrorTree | cst::TreeKind::LStatement | cst::TreeKind::RStatement => {
            unreachable!("unexpected tree: {tree:?}")
        }
    }
}

fn build_statement(tree: cst::Tree<'_>) -> Result<ast::Statement, ParseError<'_>> {
    match tree.kind {
        cst::TreeKind::LStatement => build_l_statement(tree.children),
        cst::TreeKind::RStatement => build_r_statement(tree.children),
        cst::TreeKind::ErrorTree => handle_error_tree(tree.children),

        cst::TreeKind::Program => unreachable!("unexpected tree: {tree:?}"),
    }
}

fn build_l_statement(children: Vec<cst::Child<'_>>) -> Result<ast::Statement, ParseError<'_>> {
    let mut children = children.into_iter();
    let Some(cst::Child::Token(first_token)) = children.next() else {
        unreachable!("L statement must have at least one token");
    };

    assert_eq!(
        first_token.kind,
        TokenKind::LKeyword,
        "unexpected first token {first_token:?}"
    );

    match children.next() {
        Some(cst::Child::Token(number_token)) => {
            assert_eq!(number_token.kind, TokenKind::Number);

            let parsed_number = number_token.lexeme.parse::<u32>();
            match parsed_number {
                Ok(number) => Ok(ast::Statement::LStatement { move_count: number }),
                Err(error) => Err(ParseError::InvalidNumber(number_token, error)),
            }
        }
        Some(cst::Child::Tree(tree)) => unreachable!("unexpected tree: {tree:?}"),
        None => Err(ParseError::ExpectedNumber(first_token)),
    }
}

fn build_r_statement(children: Vec<cst::Child<'_>>) -> Result<ast::Statement, ParseError<'_>> {
    let mut children = children.into_iter();
    let Some(cst::Child::Token(first_token)) = children.next() else {
        unreachable!("R statement must have at least one token");
    };

    assert_eq!(
        first_token.kind,
        TokenKind::RKeyword,
        "unexpected first token {first_token:?}"
    );

    match children.next() {
        Some(cst::Child::Token(number_token)) => {
            assert_eq!(number_token.kind, TokenKind::Number);

            let parsed_number = number_token.lexeme.parse::<u32>();
            match parsed_number {
                Ok(number) => Ok(ast::Statement::RStatement { move_count: number }),
                Err(error) => Err(ParseError::InvalidNumber(number_token, error)),
            }
        }
        None => Err(ParseError::ExpectedNumber(first_token)),

        Some(cst::Child::Tree(tree)) => unreachable!("unexpected tree: {tree:?}"),
    }
}

fn handle_error_tree(children: Vec<cst::Child<'_>>) -> Result<ast::Statement, ParseError<'_>> {
    let [cst::Child::Token(token)] = children.as_slice() else {
        unreachable!("unexpected error tree children: {children:?}")
    };

    Err(ParseError::UnexpectedToken(*token))
}
