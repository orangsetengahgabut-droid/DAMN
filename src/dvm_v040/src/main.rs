
mod ast;
mod errors;
mod value;
mod vm;

use value::Value;
use vm::{Chunk, Executor, Instruction};

fn main() {
    println!("DAMN v0.4.0 - DVM");

    let mut chunk = Chunk::new();

    // 10 + 20
    let a = chunk.add_constant(Value::Int(10));
    let b = chunk.add_constant(Value::Int(20));

    chunk.write(Instruction::Constant(a), 1);
    chunk.write(Instruction::Constant(b), 1);
    chunk.write(Instruction::Add, 1);
    chunk.write(Instruction::Print, 1);
    chunk.write(Instruction::Halt, 1);

    let mut executor = Executor::new();

    match executor.execute(&chunk) {
        Ok(_) => println!("DVM execution completed."),
        Err(error) => eprintln!("{error}"),
    }
}
