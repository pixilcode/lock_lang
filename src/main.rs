use std::{fs, process};

use clap::Parser;

use crate::vm::{ExecutionResult, Vm};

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
            for error in errors {
                println!("ERROR: {error:?}");
            }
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

    let max_dial_position = args.max_dial_position.unwrap_or(99);
    let mut vm = Vm::new(max_dial_position);

    let ExecutionResult { dial_position } = vm.execute(&bytecode);
    println!("final dial position: {dial_position}");
}
