use std::collections::{HashMap, HashSet};
use std::io::{self, Write};

use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use crate::errors::DamnError;
use crate::value::Value;

#[derive(Clone)]
struct Function {
    parameters: Vec<String>,
    body: Vec<Stmt>,
}

pub struct Interpreter {
    scopes: Vec<HashMap<String, Value>>,
    constants: Vec<HashSet<String>>,
    functions: HashMap<String, Function>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            constants: vec![HashSet::new()],
            functions: HashMap::new(),
        }
    }

    pub fn run(&mut self, statements: &[Stmt]) -> Result<(), DamnError> {
        for statement in statements {
            self.execute(statement)?;
        }
        Ok(())
    }

    fn error(message: impl Into<String>) -> DamnError {
        DamnError::new(message, 0, 0)
    }

    fn execute(&mut self, stmt: &Stmt) -> Result<Option<Value>, DamnError> {
        match stmt {
            Stmt::Let {
                name,
                value,
                is_const,
            } => {
                let result = self.evaluate(value)?;

                let scope = self.scopes.last_mut().unwrap();

                if scope.contains_key(name) {
                    return Err(Self::error(format!(
                        "Variabel '{}' sudah ada",
                        name
                    )));
                }

                scope.insert(name.clone(), result);

                if *is_const {
                    self.constants.last_mut().unwrap().insert(name.clone());
                }
            }

            Stmt::Assign { name, value } => {
                let result = self.evaluate(value)?;

                for index in (0..self.scopes.len()).rev() {
                    if self.scopes[index].contains_key(name) {
                        if self.constants[index].contains(name) {
                            return Err(Self::error(format!(
                                "Tidak bisa mengubah konstanta '{}'",
                                name
                            )));
                        }

                        self.scopes[index].insert(name.clone(), result);
                        return Ok(None);
                    }
                }

                return Err(Self::error(format!(
                    "Variabel '{}' tidak ditemukan",
                    name
                )));
            }

            Stmt::Print(expr) => {
                let value = self.evaluate(expr)?;
                println!("{}", self.interpolate(value));
            }

            Stmt::Expression(expr) => {
                self.evaluate(expr)?;
            }

            Stmt::If {
                condition,
                body,
                elif_branches,
                else_body,
            } => {
                let value = self.evaluate(condition)?;

                if Self::is_truthy(&value) {
                    self.run(body)?;
                } else {
                    let mut executed = false;

                    for (condition, branch) in elif_branches {
                        let value = self.evaluate(condition)?;

                        if Self::is_truthy(&value) {
                            self.run(branch)?;
                            executed = true;
                            break;
                        }
                    }

                    if !executed {
                        if let Some(branch) = else_body {
                            self.run(branch)?;
                        }
                    }
                }
            }

            Stmt::While { condition, body } => {
                loop {
                    let value = self.evaluate(condition)?;

                    if !Self::is_truthy(&value) {
                        break;
                    }

                    self.run(body)?;
                }
            }

            Stmt::For {
                variable,
                iterable,
                body,
            } => {
                let value = self.evaluate(iterable)?;

                let items = match value {
                    Value::List(items) => items,
                    _ => return Err(Self::error(
                        "Objek tidak bisa digunakan dalam for"
                    )),
                };

                for item in items {
                    self.scopes.last_mut().unwrap()
                        .insert(variable.clone(), item);

                    self.run(body)?;
                }

                self.scopes.last_mut().unwrap().remove(variable);
            }

            Stmt::Function {
                name,
                parameters,
                body,
            } => {
                self.functions.insert(
                    name.clone(),
                    Function {
                        parameters: parameters.clone(),
                        body: body.clone(),
                    },
                );
            }

            Stmt::Return(value) => {
                let result = match value {
                    Some(expr) => self.evaluate(expr)?,
                    None => Value::Null,
                };

                return Ok(Some(result));
            }
        }

        Ok(None)
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Value, DamnError> {
        match expr {
            Expr::Number(number) => {
                if number.fract() == 0.0 {
                    Ok(Value::Int(*number as i64))
                } else {
                    Ok(Value::Float(*number))
                }
            }

            Expr::String(value) => Ok(Value::String(value.clone())),
            Expr::Bool(value) => Ok(Value::Bool(*value)),
            Expr::Null => Ok(Value::Null),

            Expr::Variable(name) => {
                for scope in self.scopes.iter().rev() {
                    if let Some(value) = scope.get(name) {
                        return Ok(value.clone());
                    }
                }

                Err(Self::error(format!(
                    "Variabel '{}' tidak ditemukan",
                    name
                )))
            }

            Expr::List(expressions) => {
                let mut values = Vec::new();

                for expression in expressions {
                    values.push(self.evaluate(expression)?);
                }

                Ok(Value::List(values))
            }

            Expr::Unary { operator, operand } => {
                let value = self.evaluate(operand)?;

                match operator {
                    UnaryOp::Negate => {
                        match value {
                            Value::Int(number) => Ok(Value::Int(-number)),
                            Value::Float(number) => Ok(Value::Float(-number)),
                            _ => Err(Self::error("Negasi membutuhkan angka")),
                        }
                    }

                    UnaryOp::Not => {
                        Ok(Value::Bool(!Self::is_truthy(&value)))
                    }
                }
            }

            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.evaluate(left)?;

                if matches!(operator, BinaryOp::And)
                    && !Self::is_truthy(&left)
                {
                    return Ok(Value::Bool(false));
                }

                if matches!(operator, BinaryOp::Or)
                    && Self::is_truthy(&left)
                {
                    return Ok(Value::Bool(true));
                }

                let right = self.evaluate(right)?;

                self.binary(left, operator, right)
            }

            Expr::Index { object, index } => {
                let object = self.evaluate(object)?;
                let index = self.evaluate(index)?.to_integer()
                    .map_err(Self::error)?;

                match object {
                    Value::List(items) => {
                        let index = if index < 0 {
                            items.len() as i64 + index
                        } else {
                            index
                        };

                        items.get(index as usize)
                            .cloned()
                            .ok_or_else(|| Self::error("Indeks di luar batas"))
                    }

                    Value::String(text) => {
                        let chars: Vec<char> = text.chars().collect();
                        let index = if index < 0 {
                            chars.len() as i64 + index
                        } else {
                            index
                        };

                        chars.get(index as usize)
                            .map(|c| Value::String(c.to_string()))
                            .ok_or_else(|| Self::error("Indeks di luar batas"))
                    }

                    _ => Err(Self::error("Objek tidak bisa diindeks")),
                }
            }

            Expr::Call { name, arguments } => {
                let mut values = Vec::new();

                for argument in arguments {
                    values.push(self.evaluate(argument)?);
                }

                self.call(name, values)
            }
        }
    }

    fn binary(
        &self,
        left: Value,
        operator: &BinaryOp,
        right: Value,
    ) -> Result<Value, DamnError> {
        use BinaryOp::*;

        match operator {
            Add => {
                match (&left, &right) {
                    (Value::String(a), Value::String(b)) => {
                        Ok(Value::String(format!("{}{}", a, b)))
                    }
                    (Value::List(a), Value::List(b)) => {
                        let mut result = a.clone();
                        result.extend(b.clone());
                        Ok(Value::List(result))
                    }
                    _ => self.math(left, right, '+'),
                }
            }

            Subtract => self.math(left, right, '-'),
            Multiply => self.math(left, right, '*'),
            Divide => self.math(left, right, '/'),

            Equal => Ok(Value::Bool(left == right)),
            NotEqual => Ok(Value::Bool(left != right)),

            Less | Greater | LessEqual | GreaterEqual => {
                let a = left.to_number().map_err(Self::error)?;
                let b = right.to_number().map_err(Self::error)?;

                Ok(Value::Bool(match operator {
                    Less => a < b,
                    Greater => a > b,
                    LessEqual => a <= b,
                    GreaterEqual => a >= b,
                    _ => unreachable!(),
                }))
            }

            And => Ok(Value::Bool(
                Self::is_truthy(&left) && Self::is_truthy(&right)
            )),

            Or => Ok(Value::Bool(
                Self::is_truthy(&left) || Self::is_truthy(&right)
            )),
        }
    }

    fn math(
        &self,
        left: Value,
        right: Value,
        operator: char,
    ) -> Result<Value, DamnError> {
        let a = left.to_number().map_err(Self::error)?;
        let b = right.to_number().map_err(Self::error)?;

        if operator == '/' && b == 0.0 {
            return Err(Self::error("Tidak bisa membagi dengan nol"));
        }

        let result = match operator {
            '+' => a + b,
            '-' => a - b,
            '*' => a * b,
            '/' => a / b,
            _ => unreachable!(),
        };

        if !result.is_finite() {
            return Err(Self::error("Hasil angka tidak valid"));
        }

        if result.fract() == 0.0
            && result >= i64::MIN as f64
            && result <= i64::MAX as f64
        {
            Ok(Value::Int(result as i64))
        } else {
            Ok(Value::Float(result))
        }
    }

    fn call(
        &mut self,
        name: &str,
        arguments: Vec<Value>,
    ) -> Result<Value, DamnError> {
        match name {
            "input" => {
                if !arguments.is_empty() {
                    print!("{}", arguments[0].display());
                    io::stdout().flush().ok();
                }

                let mut input = String::new();

                io::stdin().read_line(&mut input)
                    .map_err(|e| Self::error(e.to_string()))?;

                Ok(Value::String(
                    input.trim_end_matches(['\r', '\n']).to_string()
                ))
            }

            "int" => {
                let value = arguments.first()
                    .ok_or_else(|| Self::error("int() membutuhkan argumen"))?;

                Ok(Value::Int(
                    value.to_integer().map_err(Self::error)?
                ))
            }

            "float" => {
                let value = arguments.first()
                    .ok_or_else(|| Self::error("float() membutuhkan argumen"))?;

                Ok(Value::Float(
                    value.to_number().map_err(Self::error)?
                ))
            }

            "str" => {
                let value = arguments.first()
                    .ok_or_else(|| Self::error("str() membutuhkan argumen"))?;

                Ok(Value::String(value.display()))
            }

            "range" => {
                let (start, end, step) = match arguments.as_slice() {
                    [end] => (0, end.to_integer().map_err(Self::error)?, 1),
                    [start, end] => (
                        start.to_integer().map_err(Self::error)?,
                        end.to_integer().map_err(Self::error)?,
                        1,
                    ),
                    [start, end, step] => (
                        start.to_integer().map_err(Self::error)?,
                        end.to_integer().map_err(Self::error)?,
                        step.to_integer().map_err(Self::error)?,
                    ),
                    _ => return Err(Self::error(
                        "range() menerima 1 sampai 3 argumen"
                    )),
                };

                if step == 0 {
                    return Err(Self::error("Step range tidak boleh nol"));
                }

                let mut result = Vec::new();
                let mut current = start;

                while if step > 0 {
                    current < end
                } else {
                    current > end
                } {
                    if result.len() >= 100_000 {
                        return Err(Self::error("range terlalu besar"));
                    }

                    result.push(Value::Int(current));
                    current = current.checked_add(step)
                        .ok_or_else(|| Self::error("range overflow"))?;
                }

                Ok(Value::List(result))
            }

            _ => {
                let function = self.functions.get(name)
                    .cloned()
                    .ok_or_else(|| Self::error(format!(
                        "Fungsi '{}' tidak ditemukan",
                        name
                    )))?;

                if arguments.len() != function.parameters.len() {
                    return Err(Self::error(format!(
                        "Fungsi '{}' membutuhkan {} argumen",
                        name,
                        function.parameters.len()
                    )));
                }

                self.scopes.push(HashMap::new());
                self.constants.push(HashSet::new());

                for (parameter, value) in
                    function.parameters.iter().zip(arguments)
                {
                    self.scopes.last_mut().unwrap()
                        .insert(parameter.clone(), value);
                }

                let mut returned = Value::Null;
                let mut result = Ok(());

                for statement in &function.body {
                    match self.execute(statement) {
                        Ok(Some(value)) => {
                            returned = value;
                            break;
                        }
                        Ok(None) => {}
                        Err(error) => {
                            result = Err(error);
                            break;
                        }
                    }
                }

                self.scopes.pop();
                self.constants.pop();

                result?;
                Ok(returned)
            }
        }
    }

    fn is_truthy(value: &Value) -> bool {
        match value {
            Value::Bool(value) => *value,
            Value::Null => false,
            Value::Int(value) => *value != 0,
            Value::Float(value) => *value != 0.0,
            Value::String(value) => !value.is_empty(),
            Value::List(value) => !value.is_empty(),
        }
    }

    fn interpolate(&self, value: Value) -> String {
        let Value::String(text) = value else {
            return value.display();
        };

        let mut result = String::new();
        let mut chars = text.chars().peekable();

        while let Some(ch) = chars.next() {
            if ch == '{' {
                let mut name = String::new();

                while let Some(&next) = chars.peek() {
                    chars.next();

                    if next == '}' {
                        break;
                    }

                    name.push(next);
                }

                let found = self.scopes.iter().rev()
                    .find_map(|scope| scope.get(&name));

                if let Some(value) = found {
                    result.push_str(&value.display());
                } else {
                    result.push('{');
                    result.push_str(&name);
                    result.push('}');
                }
            } else {
                result.push(ch);
            }
        }

        result
    }
}
