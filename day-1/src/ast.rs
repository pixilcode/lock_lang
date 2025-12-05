use std::fmt;

pub struct Program {
    pub statements: Vec<Statement>,
}

impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Program")?;
        for statement in &self.statements {
            writeln!(f, "  Statement")?;

            match statement {
                Statement::LStatement { move_count } => {
                    writeln!(f, "    L")?;
                    writeln!(f, "    {move_count}")?;
                }
                Statement::RStatement { move_count } => {
                    writeln!(f, "    R")?;
                    writeln!(f, "    {move_count}")?;
                }
            }
        }

        Ok(())
    }
}

pub enum Statement {
    LStatement { move_count: u32 },
    RStatement { move_count: u32 },
}
