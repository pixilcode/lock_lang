use std::{fs, process};

use clap::Parser;

mod ast_builder;
mod cli;
mod parser;
mod span;
mod tokenizer;

fn main() {
    let cli = cli::Args::parse();
    let file_contents = fs::read_to_string(cli.path);

    let file_contents = match file_contents {
        Ok(file_contents) => file_contents,
        Err(error) => {
            eprintln!("error: {error}");
            process::exit(1);
        }
    };

    let tokens = tokenizer::tokenize(&file_contents);

    let cst = parser::parse(&tokens);

    println!("{cst}");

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

    println!("{ast}");
}
