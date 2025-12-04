use std::cell::Cell;

use crate::{
    parser::cst::{self, TreeKind},
    tokenizer::{Token, TokenKind},
};

enum Event {
    Open { kind: TreeKind },
    Close,
    Advance,
}

pub struct MarkOpened {
    index: usize,
}

pub struct Parser<'tokens, 'source> {
    tokens: &'tokens [Token<'source>],
    pos: usize,
    fuel: Cell<u32>,
    events: Vec<Event>,
}

const MAX_FUEL: u32 = 256;

impl<'tokens, 'source> Parser<'tokens, 'source> {
    pub fn new(tokens: &'tokens [Token<'source>]) -> Self {
        Self {
            tokens,
            pos: 0,
            fuel: Cell::new(MAX_FUEL),
            events: Vec::new(),
        }
    }

    pub fn open(&mut self) -> MarkOpened {
        let mark = MarkOpened {
            index: self.events.len(),
        };

        self.events.push(Event::Open {
            kind: TreeKind::ErrorTree,
        });

        mark
    }

    pub fn close(&mut self, m: MarkOpened, kind: TreeKind) {
        self.events[m.index] = Event::Open { kind };
        self.events.push(Event::Close);
    }

    pub fn advance(&mut self) {
        assert!(!self.eof());
        self.fuel.set(MAX_FUEL);
        self.events.push(Event::Advance);
        self.pos += 1;
    }

    pub fn eof(&self) -> bool {
        self.pos == self.tokens.len()
    }

    pub fn nth(&self, lookahead: usize) -> TokenKind {
        if self.fuel.get() == 0 {
            panic!("parser is stuck")
        }

        self.fuel.update(|fuel| fuel - 1);
        self.tokens
            .get(self.pos + lookahead)
            .map_or(TokenKind::Eof, |it| it.kind)
    }

    pub fn at(&self, kind: TokenKind) -> bool {
        self.nth(0) == kind
    }

    pub fn eat(&mut self, kind: TokenKind) -> bool {
        if self.at(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    pub fn expect(&mut self, kind: TokenKind) {
        if self.eat(kind) {
            return;
        }

        // TODO: error reporting
        eprintln!("expected {kind:?}");
    }

    pub fn advance_with_error(&mut self, error: &str) {
        let m = self.open();
        // TODO: error reporting
        eprintln!("{error}");
        self.advance();
        self.close(m, TreeKind::ErrorTree);
    }

    pub fn build_tree(self) -> cst::Tree<'source> {
        let mut tokens = self.tokens.iter();
        let mut events = self.events;
        let mut stack = Vec::new();

        // Special case: pop the last `Close` event to ensure
        // that the stack is non-empty inside the loop
        assert!(matches!(events.pop(), Some(Event::Close)));

        for event in events {
            match event {
                // Starting a new node; just push an empty tree to the stack
                Event::Open { kind } => stack.push(cst::Tree {
                    kind,
                    children: Vec::new(),
                }),

                // A tree is done
                // Pop it off the stack and append to a new current tree
                Event::Close => {
                    let tree = stack.pop().unwrap();
                    stack
                        .last_mut()
                        // If we don't pop the last `Close` before this loop,
                        // this unwrap would trigger for it
                        .unwrap()
                        .children
                        .push(cst::Child::Tree(tree));
                }

                // Consume a token and append it to the current tree
                Event::Advance => {
                    let token = tokens.next().unwrap();
                    stack
                        .last_mut()
                        .unwrap()
                        .children
                        .push(cst::Child::Token(*token))
                }
            }
        }

        // Our parser will guarantee that all the trees are closed
        // and cover the entirety of tokens
        assert!(stack.len() == 1);
        assert!(tokens.next().is_none());

        stack.pop().unwrap()
    }
}
