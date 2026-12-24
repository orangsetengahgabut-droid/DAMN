use crate::value::Value;

use super::bytecode::Instruction;

/// A compiled unit of DAMN code.
///
/// `lines[i]` is the source line associated with `code[i]`.
#[derive(Debug, Clone, Default)]
pub struct Chunk {
    pub code: Vec<Instruction>,
    pub constants: Vec<Value>,
    pub lines: Vec<usize>,
}

impl Chunk {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn write(&mut self, instruction: Instruction, line: usize) -> usize {
        let index = self.code.len();
        self.code.push(instruction);
        self.lines.push(line);
        index
    }

    pub fn add_constant(&mut self, value: Value) -> usize {
        self.constants.push(value);
        self.constants.len() - 1
    }

    /// Replace a placeholder jump with its absolute instruction destination.
    pub fn patch_jump(&mut self, instruction_index: usize, target: usize) -> Result<(), String> {
        let instruction = self
            .code
            .get_mut(instruction_index)
            .ok_or_else(|| format!("Invalid jump instruction index: {instruction_index}"))?;

        match instruction {
            Instruction::Jump(destination)
            | Instruction::JumpIfFalse(destination)
            | Instruction::Loop(destination) => {
                *destination = target;
                Ok(())
            }
            _ => Err(format!(
                "Instruction at index {instruction_index} is not a jump"
            )),
        }
    }

    pub fn line_at(&self, instruction_index: usize) -> usize {
        self.lines.get(instruction_index).copied().unwrap_or(0)
    }

    pub fn is_consistent(&self) -> bool {
        self.code.len() == self.lines.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::bytecode::Instruction;

    #[test]
    fn write_tracks_source_line() {
        let mut chunk = Chunk::new();
        let index = chunk.write(Instruction::Null, 12);

        assert_eq!(index, 0);
        assert_eq!(chunk.line_at(0), 12);
        assert!(chunk.is_consistent());
    }

    #[test]
    fn constants_return_stable_indices() {
        let mut chunk = Chunk::new();

        assert_eq!(chunk.add_constant(Value::Int(10)), 0);
        assert_eq!(chunk.add_constant(Value::Int(20)), 1);
        assert_eq!(chunk.constants.len(), 2);
    }

    #[test]
    fn jump_can_be_patched() {
        let mut chunk = Chunk::new();
        chunk.write(Instruction::Jump(usize::MAX), 1);

        assert!(chunk.patch_jump(0, 8).is_ok());
        assert_eq!(chunk.code[0], Instruction::Jump(8));
    }
}
