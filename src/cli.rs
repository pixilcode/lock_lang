use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    // Path to the file to run
    pub path: PathBuf,

    // The highest position the lock dial can
    // be in
    #[arg(long)]
    pub max_dial_position: Option<u32>,

    // The initial position of the lock dial
    #[arg(long)]
    pub initial_dial_position: Option<u32>,

    // Print the tokens
    #[arg(long)]
    pub debug_tokens: bool,

    // Print the concrete syntax tree
    #[arg(long)]
    pub debug_cst: bool,

    // Print the abstract syntax tree
    #[arg(long)]
    pub debug_ast: bool,

    // Print the bytecode
    #[arg(long)]
    pub debug_bytecode: bool,

    // Print VM execution steps
    #[arg(long)]
    pub debug_vm: bool,
}
