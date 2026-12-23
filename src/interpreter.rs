use std::collections::{HashMap, HashSet};
use std::io::{self, Write};
use std::rc::Rc;

use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use crate::errors::DamnError;
use crate::value::Value;

struct Function {
    parameters: Vec<String>,
    body: Vec<Stmt>,
}

pub struct Interpreter {
    scopes: Vec<HashMap<String, Value>>,
    constants: Vec<HashSet<String>>,
    functions: HashMap<String, Rc<Function>>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            constants: vec![HashSet::new()],
            functions: HashMap::new(),
        }
    }

    // Bagian kode Interpreter lainnya tetap seperti sebelumnya.

    // Pada bagian Stmt::Function, gunakan:
    //
    // Stmt::Function {
    //     name,
    //     parameters,
    //     body,
    // } => {
    //     self.functions.insert(
    //         name.clone(),
    //         Rc::new(Function {
    //             parameters: parameters.clone(),
    //             body: body.clone(),
    //         }),
    //     );
    // }

    // Pada bagian pemanggilan function, tetap gunakan:
    //
    // let function = self.functions.get(name)
    //     .cloned()
    //     .ok_or_else(|| Self::error(format!(
    //         "Fungsi '{}' tidak ditemukan",
    //         name
    //     )))?;
}
