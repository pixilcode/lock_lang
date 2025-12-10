pub struct Vm {
    max_dial_position: u32,
    dial_position: u32,
}

pub struct ExecutionResult {
    pub dial_position: u32,
}

// TODO: running/not running typestate?
impl Vm {
    pub fn new(max_dial_position: u32) -> Self {
        Self {
            max_dial_position,
            dial_position: 0,
        }
    }

    pub fn execute(&mut self, bytecode: &[u8]) -> ExecutionResult {
        todo!()
    }
}
