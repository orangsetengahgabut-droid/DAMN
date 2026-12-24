use crate::value::Value;

/// One typed DVM instruction.
///
/// v0.4.0 starts with a typed instruction representation for safety and easy
/// debugging. Compact byte encoding can be introduced later without changing
/// the language syntax or compiler-facing API.
#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    Constant(usize),
    Null,
    True,
    False,

    GetGlobal(String),
    DefineGlobal { name: String, is_const: bool },
    SetGlobal(String),

    Pop,
    Print,

    Add,
    Subtract,
    Multiply,
    Divide,
    Negate,
    Not,

    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,

    Jump(usize),
    JumpIfFalse(usize),
    Loop(usize),

    BuildList(usize),
    Index,
    Call { name: String, argument_count: usize },
    Return,
    Halt,
}

/// Values stored in a chunk's constant pool.
pub type Constant = Value;
