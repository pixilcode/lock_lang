//! A resilient parser based off of https://matklad.github.io/2023/05/21/resilient-ll-parsing-tutorial.html

use crate::{
    parser::{cst::TreeKind, parser_impl::Parser},
    tokenizer::{Token, TokenKind},
};

pub mod cst;
mod parser_impl;

pub fn parse<'source>(tokens: &[Token<'source>]) -> cst::Tree<'source> {
    let mut p = Parser::new(tokens);
    program(&mut p);
    p.build_tree()
}

fn program(p: &mut Parser<'_, '_>) {
    let m = p.open();

    while !p.eof() {
        p.eat(TokenKind::Spaces);

        if p.at(TokenKind::LKeyword) {
            l_statement(p)
        } else if p.at(TokenKind::RKeyword) {
            r_statement(p)
        } else if p.at(TokenKind::Comment) {
            p.expect(TokenKind::Comment);
        } else if !p.at(TokenKind::Spaces) && !p.at(TokenKind::Newline) {
            p.advance_with_error("expected statement, comment, or empty line");
        }

        p.eat(TokenKind::Spaces);

        if !p.eof() {
            p.expect(TokenKind::Newline);
        }
    }

    p.close(m, TreeKind::Program);
}

fn l_statement(p: &mut Parser<'_, '_>) {
    assert!(p.at(TokenKind::LKeyword));
    let m = p.open();

    p.expect(TokenKind::LKeyword);
    p.expect(TokenKind::Number);

    p.close(m, TreeKind::LStatement);
}

fn r_statement(p: &mut Parser<'_, '_>) {
    assert!(p.at(TokenKind::RKeyword));
    let m = p.open();

    p.expect(TokenKind::RKeyword);
    p.expect(TokenKind::Number);

    p.close(m, TreeKind::RStatement);
}
