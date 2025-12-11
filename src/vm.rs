use crate::bytecode::Instruction;

pub struct Vm {
    max_dial_position: u32,
    dial_position: u32,
    dial_position_at_zero_count: u32,
}

pub struct ExecutionResult {
    pub dial_position: u32,
    pub dial_position_at_zero_count: u32,
}

impl Vm {
    pub fn new(max_dial_position: u32) -> Self {
        Self {
            max_dial_position,
            dial_position: 0,
            dial_position_at_zero_count: 0,
        }
    }

    pub fn execute(&mut self, bytecode: &[u8]) -> ExecutionResult {
        let mut rest_bytecode = bytecode;

        loop {
            let split_bytecode = rest_bytecode.split_first();
            let Some((instruction_byte, rest)) = split_bytecode else {
                break;
            };

            let instruction = match Instruction::try_from(*instruction_byte) {
                Ok(instruction) => instruction,
                Err(byte) => panic!("invalid instruction byte: {byte}"),
            };

            match instruction {
                Instruction::LInstruction => {
                    let split_bytecode = rest.split_first_chunk::<4>();
                    let Some((number_bytes, rest)) = split_bytecode else {
                        let remaining = rest.len();
                        panic!(
                            "not enough bytes! instruction: {instruction:?}, remaining: {remaining}"
                        );
                    };

                    let move_count = u32::from_le_bytes(*number_bytes) % self.max_dial_position;

                    if move_count > self.dial_position {
                        self.dial_position =
                            self.dial_position + self.max_dial_position - move_count
                    } else {
                        self.dial_position -= move_count
                    }

                    rest_bytecode = rest;
                }
                Instruction::RInstruction => {
                    let split_bytecode = rest.split_first_chunk::<4>();
                    let Some((number_bytes, rest)) = split_bytecode else {
                        let remaining = rest.len();
                        panic!(
                            "not enough bytes! instruction: {instruction:?}, remaining: {remaining}"
                        );
                    };

                    let move_count = u32::from_le_bytes(*number_bytes) % self.max_dial_position;

                    self.dial_position = (self.dial_position + move_count) % self.max_dial_position;

                    rest_bytecode = rest;
                }
            }

            if self.dial_position == 0 {
                self.dial_position_at_zero_count += 1;
            }
        }

        ExecutionResult {
            dial_position: self.dial_position,
            dial_position_at_zero_count: self.dial_position_at_zero_count,
        }
    }
}
