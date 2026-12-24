mod token;
mod lexer;
mod ast;
mod parser;
mod value;
mod interpreter;
mod errors;
mod vm;

use std::env;
use std::fs;
use std::process;

use lexer::Lexer;
use parser::Parser;
use interpreter::Interpreter;
use vm::{Compiler, Executor};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn parse_source(filename: &str) -> String {
    match fs::read_to_string(filename) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("File Error: {}", error);
            process::exit(1);
        }
    }
}

fn run_interpreter(filename: &str) {
    let source = parse_source(filename);

    let tokens = match Lexer::new(&source).tokenize() {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("Lexer Error: {}", error);
            process::exit(1);
        }
    };

    let mut parser = Parser::new(tokens);
    let statements = match parser.parse() {
        Ok(statements) => statements,
        Err(error) => {
            eprintln!("Parser Error: {}", error);
            process::exit(1);
        }
    };

    let mut interpreter = Interpreter::new();
    if let Err(error) = interpreter.run(&statements) {
        eprintln!("Runtime Error: {}", error);
        process::exit(1);
    }
}

fn run_dvm(filename: &str) {
    let source = parse_source(filename);

    let tokens = match Lexer::new(&source).tokenize() {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("Lexer Error: {}", error);
            process::exit(1);
        }
    };

    let mut parser = Parser::new(tokens);
    let statements = match parser.parse() {
        Ok(statements) => statements,
        Err(error) => {
            eprintln!("Parser Error: {}", error);
            process::exit(1);
        }
    };

    let chunk = match Compiler::new().compile(&statements) {
        Ok(chunk) => chunk,
        Err(error) => {
            eprintln!("Compiler Error: {}", error);
            process::exit(1);
        }
    };

    let mut executor = Executor::new();
    if let Err(error) = executor.execute(&chunk) {
        eprintln!("DVM Runtime Error: {}", error);
        process::exit(1);
    }
}

fn print_help() {
    println!("DAMN Programming Language v{}", VERSION);
    println!();
    println!("Usage:");
    println!("  damn run <file.damn>                  Run with legacy interpreter");
    println!("  damn dvm <file.damn>                  Run with DVM v0.4.0");
    println!("  damn run --engine dvm <file.damn>     Run with DVM v0.4.0");
    println!("  damn version");
    println!("  damn help");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        process::exit(1);
    }

    match args[1].as_str() {
        "run" => {
            match args.as_slice() {
                [_, _, filename] => run_interpreter(filename),
                [_, _, flag, engine, filename]
                    if flag == "--engine" && engine == "dvm" => run_dvm(filename),
                _ => {
                    eprintln!("Usage: damn run <file.damn> | damn run --engine dvm <file.damn>");
                    process::exit(1);
                }
            }
        }
        "dvm" => {
            if args.len() != 3 {
                eprintln!("Usage: damn dvm <file.damn>");
                process::exit(1);
            }
            run_dvm(&args[2]);
        }
        "version" | "--version" | "-V" => println!("DAMN v{}", VERSION),
        "help" | "--help" | "-h" => print_help(),
        filename => {
            if args.len() != 2 {
                eprintln!("Invalid arguments. Use 'damn help'.");
                process::exit(1);
            }
            // Preserve v0.3 CLI behavior until DVM feature parity is reached.
            run_interpreter(filename);
        }
    }
}
