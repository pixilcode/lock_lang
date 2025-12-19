use crate::{ast, bytecode};

pub fn compile(program: ast::Program) -> Vec<u8> {
    let mut bytecode = Vec::new();

    for statement in program.statements {
        match statement {
            ast::Statement::LStatement { move_count } => {
                bytecode.push(bytecode::Instruction::LInstruction as u8);
                bytecode.extend(move_count.to_le_bytes());
            }
            ast::Statement::RStatement { move_count } => {
                bytecode.push(bytecode::Instruction::RInstruction as u8);
                bytecode.extend(move_count.to_le_bytes());
            }
        }
    }

    bytecode
}
