use std::fmt;

use crate::tokenizer::Token;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKind {
    Program,
    LStatement,
    RStatement,
    ErrorTree,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree<'source> {
    pub kind: TreeKind,
    pub children: Vec<Child<'source>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Child<'source> {
    Token(Token<'source>),
    Tree(Tree<'source>),
}

impl fmt::Display for Tree<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pretty_print(f, self, 0)
    }
}

const INDENT_SPACES: usize = 2;
fn pretty_print(f: &mut fmt::Formatter<'_>, tree: &Tree<'_>, level: usize) -> fmt::Result {
    let indent = " ".repeat(level * INDENT_SPACES);
    let tree_kind = tree.kind;
    writeln!(f, "{indent}{tree_kind:?}")?;

    for child in &tree.children {
        match child {
            Child::Token(token) => {
                pretty_print_token(f, token, level + 1)?;
            }
            Child::Tree(child_tree) => {
                pretty_print(f, child_tree, level + 1)?;
            }
        }
    }

    Ok(())
}

fn pretty_print_token(f: &mut fmt::Formatter<'_>, token: &Token<'_>, level: usize) -> fmt::Result {
    let indent = " ".repeat(level * INDENT_SPACES);

    let kind = token.kind;
    let lexeme = token.lexeme;
    let span_line = token.span.line;
    let span_column = token.span.column;

    writeln!(f, "{indent}{kind:?}({lexeme:?})[{span_line}:{span_column}]")
}
