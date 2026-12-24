mod token;
mod lexer;
mod ast;
mod parser;
mod value;
mod interpreter;
mod errors;

use std::env;
use std::fs;
use std::process;

use lexer::Lexer;
use parser::Parser;
use interpreter::Interpreter;

const VERSION: &str = "0.3.0";

fn run_file(filename: &str) {
    let source = match fs::read_to_string(filename) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("File Error: {}", error);
            process::exit(1);
        }
    };

    let tokens = match Lexer::new(&source).tokenize() {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("Lexer Error: {}", error);
            process::exit(1);
        }
    };

    let statements = match Parser::new(tokens).parse() {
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

fn print_help() {
    println!("DAMN Programming Language v{}", VERSION);
    println!();
    println!("Usage:");
    println!("  damn run <file.damn>");
    println!("  damn <file.damn>");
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
            if args.len() != 3 {
                eprintln!("Usage: damn run <file.damn>");
                process::exit(1);
            }
            run_file(&args[2]);
        }

        "version" | "--version" | "-V" => {
            println!("DAMN v{}", VERSION);
        }

        "help" | "--help" | "-h" => {
            print_help();
        }

        filename => {
            if args.len() != 2 {
                eprintln!("Invalid arguments. Use 'damn help'.");
                process::exit(1);
            }
            run_file(filename);
        }
    }
}
