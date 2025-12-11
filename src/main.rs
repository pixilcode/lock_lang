use std::{fs, process};

use clap::Parser;

use crate::vm::{ExecutionMode, ExecutionResult, Vm};

mod ast;
mod ast_builder;
mod bytecode;
mod cli;
mod compiler;
mod cst;
mod parser;
mod span;
mod tokenizer;
mod vm;

fn main() {
    let args = cli::Args::parse();
    let file_contents = fs::read_to_string(args.path);

    let file_contents = match file_contents {
        Ok(file_contents) => file_contents,
        Err(error) => {
            eprintln!("error: {error}");
            process::exit(1);
        }
    };

    let tokens = tokenizer::tokenize(&file_contents);

    if args.debug_tokens {
        for token in &tokens {
            println!("{token}");
        }
    }

    let cst = parser::parse(&tokens);

    if args.debug_cst {
        println!("{cst}");
    }

    let ast = ast_builder::build_ast(cst);
    let ast = match ast {
        Ok(ast) => ast,
        Err(errors) => {
            handle_parse_errors(errors);
            return;
        }
    };

    if args.debug_ast {
        println!("{ast}");
    }

    let bytecode = compiler::compile(ast);

    if args.debug_bytecode {
        // TODO: build a disassembler
        println!("{bytecode:?}");
    }

    let initial_dial_position = args.initial_dial_position.unwrap_or(0);
    let max_dial_position = args.max_dial_position.unwrap_or(99);
    let execution_mode = if args.debug_vm {
        ExecutionMode::Debug
    } else {
        ExecutionMode::Standard
    };

    let mut vm = Vm::new(initial_dial_position, max_dial_position, execution_mode);

    let ExecutionResult {
        dial_position,
        dial_position_at_zero_count,
    } = vm.execute(&bytecode);

    println!("final dial position: {dial_position}");
    println!("'dial position at zero' count: {dial_position_at_zero_count}")
}

fn handle_parse_errors(errors: Vec<ast_builder::ParseError<'_>>) {
    for error in errors {
        let error_msg = match error {
            ast_builder::ParseError::UnexpectedToken(token) => {
                format!("unexpected token: {token}")
            }
            ast_builder::ParseError::InvalidNumber(token, parse_int_error) => {
                let number_lexeme = token.lexeme;
                format!("invalid number: {number_lexeme} ({token}, {parse_int_error})")
            }
            ast_builder::ParseError::ExpectedNumber(token) => {
                let token_kind = token.kind;
                format!("expected number token, found {token_kind:?} ({token})")
            }
        };

        eprintln!("ERROR {error_msg:?}");
    }
}
