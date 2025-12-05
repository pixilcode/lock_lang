use std::num;

use crate::{
    ast_builder::ast::Program,
    parser::cst::{self, Child, TreeKind},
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
        TreeKind::Program => {
            let mut statements = vec![];
            let mut errors = vec![];

            for child in tree.children {
                match child {
                    Child::Token(token) => {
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

                    Child::Tree(tree) => match build_statement(tree) {
                        Ok(statement) => statements.push(statement),
                        Err(statement_errors) => errors.push(statement_errors),
                    },
                }
            }

            if errors.is_empty() {
                Ok(Program { statements })
            } else {
                Err(errors)
            }
        }

        TreeKind::ErrorTree | TreeKind::LStatement | TreeKind::RStatement => {
            unreachable!("unexpected tree: {tree:?}")
        }
    }
}

fn build_statement(tree: cst::Tree<'_>) -> Result<ast::Statement, ParseError<'_>> {
    match tree.kind {
        TreeKind::LStatement => build_l_statement(tree.children),
        TreeKind::RStatement => build_r_statement(tree.children),
        TreeKind::ErrorTree => handle_error_tree(tree.children),

        TreeKind::Program => unreachable!("unexpected tree: {tree:?}"),
    }
}

fn build_l_statement(children: Vec<Child<'_>>) -> Result<ast::Statement, ParseError<'_>> {
    let mut children = children.into_iter();
    let Some(Child::Token(first_token)) = children.next() else {
        unreachable!("L statement must have at least one token");
    };

    assert_eq!(
        first_token.kind,
        TokenKind::LKeyword,
        "unexpected first token {first_token:?}"
    );

    match children.next() {
        Some(Child::Token(number_token)) => {
            assert_eq!(number_token.kind, TokenKind::Number);

            let parsed_number = number_token.lexeme.parse::<u32>();
            match parsed_number {
                Ok(number) => Ok(ast::Statement::LStatement { move_count: number }),
                Err(error) => Err(ParseError::InvalidNumber(number_token, error)),
            }
        }
        Some(Child::Tree(tree)) => unreachable!("unexpected tree: {tree:?}"),
        None => Err(ParseError::ExpectedNumber(first_token)),
    }
}

fn build_r_statement(children: Vec<Child<'_>>) -> Result<ast::Statement, ParseError<'_>> {
    let mut children = children.into_iter();
    let Some(Child::Token(first_token)) = children.next() else {
        unreachable!("R statement must have at least one token");
    };

    assert_eq!(
        first_token.kind,
        TokenKind::RKeyword,
        "unexpected first token {first_token:?}"
    );

    match children.next() {
        Some(Child::Token(number_token)) => {
            assert_eq!(number_token.kind, TokenKind::Number);

            let parsed_number = number_token.lexeme.parse::<u32>();
            match parsed_number {
                Ok(number) => Ok(ast::Statement::RStatement { move_count: number }),
                Err(error) => Err(ParseError::InvalidNumber(number_token, error)),
            }
        }
        None => Err(ParseError::ExpectedNumber(first_token)),

        Some(Child::Tree(tree)) => unreachable!("unexpected tree: {tree:?}"),
    }
}

fn handle_error_tree(children: Vec<Child<'_>>) -> Result<ast::Statement, ParseError<'_>> {
    let [Child::Token(token)] = children.as_slice() else {
        unreachable!("unexpected error tree children: {children:?}")
    };

    Err(ParseError::UnexpectedToken(*token))
}

pub mod ast {
    use std::fmt;

    pub struct Program {
        pub statements: Vec<Statement>,
    }

    impl fmt::Display for Program {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            writeln!(f, "Program")?;
            for statement in &self.statements {
                writeln!(f, "  Statement")?;

                match statement {
                    Statement::LStatement { move_count } => {
                        writeln!(f, "    L")?;
                        writeln!(f, "    {move_count}")?;
                    }
                    Statement::RStatement { move_count } => {
                        writeln!(f, "    R")?;
                        writeln!(f, "    {move_count}")?;
                    }
                }
            }

            Ok(())
        }
    }

    pub enum Statement {
        LStatement { move_count: u32 },
        RStatement { move_count: u32 },
    }
}
