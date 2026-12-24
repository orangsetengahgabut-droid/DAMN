
use std::collections::{HashMap, HashSet};
use std::io;

use crate::errors::DamnError;
use crate::value::Value;

use super::{Chunk, Instruction};

pub struct Executor {
    stack: Vec<Value>,
    globals: HashMap<String, Value>,
    constants: HashSet<String>,
}

impl Executor {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            globals: HashMap::new(),
            constants: HashSet::new(),
        }
    }

    pub fn execute(
        &mut self,
        chunk: &Chunk,
    ) -> Result<Option<Value>, DamnError> {
        if !chunk.is_consistent() {
            return Err(self.error(chunk, 0, "Invalid chunk structure"));
        }

        let mut ip = 0usize;

        while ip < chunk.code.len() {
            let current_ip = ip;
            let instruction = chunk.code[ip].clone();
            ip += 1;

            match instruction {
                Instruction::Constant(index) => {
                    let value = chunk.constants.get(index)
                        .cloned()
                        .ok_or_else(|| self.error(
                            chunk,
                            current_ip,
                            "Invalid constant index",
                        ))?;

                    self.stack.push(value);
                }

                Instruction::Null => self.stack.push(Value::Null),
                Instruction::True => self.stack.push(Value::Bool(true)),
                Instruction::False => self.stack.push(Value::Bool(false)),

                Instruction::GetGlobal(name) => {
                    let value = self.globals.get(&name)
                        .cloned()
                        .ok_or_else(|| self.error(
                            chunk,
                            current_ip,
                            &format!("Undefined variable '{}'", name),
                        ))?;

                    self.stack.push(value);
                }

                Instruction::DefineGlobal { name, is_const } => {
                    let value = self.pop(chunk, current_ip)?;

                    if self.globals.contains_key(&name) {
                        return Err(self.error(
                            chunk,
                            current_ip,
                            &format!("Variable '{}' already exists", name),
                        ));
                    }

                    self.globals.insert(name.clone(), value);

                    if is_const {
                        self.constants.insert(name);
                    }
                }

                Instruction::SetGlobal(name) => {
                    let value = self.pop(chunk, current_ip)?;

                    if !self.globals.contains_key(&name) {
                        return Err(self.error(
                            chunk,
                            current_ip,
                            &format!("Undefined variable '{}'", name),
                        ));
                    }

                    if self.constants.contains(&name) {
                        return Err(self.error(
                            chunk,
                            current_ip,
                            &format!("Cannot modify constant '{}'", name),
                        ));
                    }

                    self.globals.insert(name, value);
                }

                Instruction::Pop => {
                    self.pop(chunk, current_ip)?;
                }

                Instruction::Print => {
                    let value = self.pop(chunk, current_ip)?;
                    println!("{}", value);
                }

                Instruction::Add => self.binary_add(chunk, current_ip)?,
                Instruction::Subtract => self.binary_numeric(chunk, current_ip, |a, b| a - b)?,
                Instruction::Multiply => self.binary_numeric(chunk, current_ip, |a, b| a * b)?,
                Instruction::Divide => {
                    let b = self.pop(chunk, current_ip)?;
                    let a = self.pop(chunk, current_ip)?;

                    let divisor = self.number(&b, chunk, current_ip)?;

                    if divisor == 0.0 {
                        return Err(self.error(chunk, current_ip, "Division by zero"));
                    }

                    let result = self.number(&a, chunk, current_ip)? / divisor;
                    self.stack.push(Self::number_to_value(result));
                }

                Instruction::Negate => {
                    let value = self.pop(chunk, current_ip)?;

                    match value {
                        Value::Int(n) => {
                            let result = n.checked_neg().ok_or_else(|| {
                                self.error(chunk, current_ip, "Integer overflow")
                            })?;

                            self.stack.push(Value::Int(result));
                        }
                        other => {
                            let number = self.number(&other, chunk, current_ip)?;
                            self.stack.push(Value::Float(-number));
                        }
                    }
                }

                Instruction::Not => {
                    let value = self.pop(chunk, current_ip)?;
                    self.stack.push(Value::Bool(!Self::truthy(&value)));
                }

                Instruction::Equal => self.compare(chunk, current_ip, |a, b| a == b)?,
                Instruction::NotEqual => self.compare(chunk, current_ip, |a, b| a != b)?,

                Instruction::Less => self.compare_numeric(chunk, current_ip, |a, b| a < b)?,
                Instruction::Greater => self.compare_numeric(chunk, current_ip, |a, b| a > b)?,
                Instruction::LessEqual => self.compare_numeric(chunk, current_ip, |a, b| a <= b)?,
                Instruction::GreaterEqual => self.compare_numeric(chunk, current_ip, |a, b| a >= b)?,

                Instruction::Jump(target) => {
                    self.check_jump(chunk, current_ip, target)?;
                    ip = target;
                }

                Instruction::JumpIfFalse(target) => {
                    self.check_jump(chunk, current_ip, target)?;

                    let condition = self.peek(chunk, current_ip)?;

                    if !Self::truthy(condition) {
                        ip = target;
                    }
                }

                Instruction::Loop(target) => {
                    self.check_jump(chunk, current_ip, target)?;
                    ip = target;
                }

                Instruction::BuildList(count) => {
                    if self.stack.len() < count {
                        return Err(self.error(chunk, current_ip, "Stack underflow"));
                    }

                    let start = self.stack.len() - count;
                    let values = self.stack.drain(start..).collect();

                    self.stack.push(Value::List(values));
                }

                Instruction::Index => {
                    let index = self.pop(chunk, current_ip)?;
                    let object = self.pop(chunk, current_ip)?;

                    let index = index.to_integer().map_err(|e| {
                        self.error(chunk, current_ip, &e)
                    })?;

                    let value = match object {
                        Value::List(values) => {
                            let index = Self::normalize_index(index, values.len())
                                .ok_or_else(|| self.error(
                                    chunk,
                                    current_ip,
                                    "List index out of bounds",
                                ))?;

                            values[index].clone()
                        }

                        Value::String(value) => {
                            let chars: Vec<char> = value.chars().collect();

                            let index = Self::normalize_index(index, chars.len())
                                .ok_or_else(|| self.error(
                                    chunk,
                                    current_ip,
                                    "String index out of bounds",
                                ))?;

                            Value::String(chars[index].to_string())
                        }

                        other => {
                            return Err(self.error(
                                chunk,
                                current_ip,
                                &format!(
                                    "Cannot index {}",
                                    other.type_name()
                                ),
                            ));
                        }
                    };

                    self.stack.push(value);
                }

                Instruction::Call { name, argument_count } => {
                    let arguments = self.take_arguments(
                        argument_count,
                        chunk,
                        current_ip,
                    )?;

                    let result = self.call_builtin(
                        &name,
                        arguments,
                        chunk,
                        current_ip,
                    )?;

                    self.stack.push(result);
                }

                Instruction::Return => {
                    let result = if self.stack.is_empty() {
                        Value::Null
                    } else {
                        self.pop(chunk, current_ip)?
                    };

                    return Ok(Some(result));
                }

                Instruction::Halt => {
                    return Ok(None);
                }
            }
        }

        Ok(None)
    }

    fn pop(&mut self, chunk: &Chunk, ip: usize) -> Result<Value, DamnError> {
        self.stack.pop().ok_or_else(|| {
            self.error(chunk, ip, "Stack underflow")
        })
    }

    fn peek(&self, chunk: &Chunk, ip: usize) -> Result<&Value, DamnError> {
        self.stack.last().ok_or_else(|| {
            self.error(chunk, ip, "Stack underflow")
        })
    }

    fn error(&self, chunk: &Chunk, ip: usize, message: &str) -> DamnError {
        DamnError::new(message, chunk.line_at(ip), 0)
    }

    fn check_jump(
        &self,
        chunk: &Chunk,
        ip: usize,
        target: usize,
    ) -> Result<(), DamnError> {
        if target > chunk.code.len() {
            return Err(self.error(chunk, ip, "Invalid jump destination"));
        }

        Ok(())
    }

    fn truthy(value: &Value) -> bool {
        match value {
            Value::Bool(false) | Value::Null => false,
            _ => true,
        }
    }

    fn number(
        &self,
        value: &Value,
        chunk: &Chunk,
        ip: usize,
    ) -> Result<f64, DamnError> {
        value.to_number().map_err(|e| {
            self.error(chunk, ip, &e)
        })
    }

    fn number_to_value(number: f64) -> Value {
        if number.is_finite()
            && number.fract() == 0.0
            && number >= i64::MIN as f64
            && number < 9223372036854775808.0
        {
            Value::Int(number as i64)
        } else {
            Value::Float(number)
        }
    }

    fn binary_add(
        &mut self,
        chunk: &Chunk,
        ip: usize,
    ) -> Result<(), DamnError> {
        let b = self.pop(chunk, ip)?;
        let a = self.pop(chunk, ip)?;

        let result = match (a, b) {
            (Value::String(a), Value::String(b)) => {
                Value::String(a + &b)
            }
            (Value::List(mut a), Value::List(b)) => {
                a.extend(b);
                Value::List(a)
            }
            (a, b) => {
                let a = self.number(&a, chunk, ip)?;
                let b = self.number(&b, chunk, ip)?;
                Self::number_to_value(a + b)
            }
        };

        self.stack.push(result);
        Ok(())
    }

    fn binary_numeric<F>(
        &mut self,
        chunk: &Chunk,
        ip: usize,
        operation: F,
    ) -> Result<(), DamnError>
    where
        F: FnOnce(f64, f64) -> f64,
    {
        let b = self.pop(chunk, ip)?;
        let a = self.pop(chunk, ip)?;

        let a = self.number(&a, chunk, ip)?;
        let b = self.number(&b, chunk, ip)?;

        self.stack.push(Self::number_to_value(operation(a, b)));
        Ok(())
    }

    fn compare<F>(
        &mut self,
        chunk: &Chunk,
        ip: usize,
        operation: F,
    ) -> Result<(), DamnError>
    where
        F: FnOnce(&Value, &Value) -> bool,
    {
        let b = self.pop(chunk, ip)?;
        let a = self.pop(chunk, ip)?;

        self.stack.push(Value::Bool(operation(&a, &b)));
        Ok(())
    }

    fn compare_numeric<F>(
        &mut self,
        chunk: &Chunk,
        ip: usize,
        operation: F,
    ) -> Result<(), DamnError>
    where
        F: FnOnce(f64, f64) -> bool,
    {
        let b = self.pop(chunk, ip)?;
        let a = self.pop(chunk, ip)?;

        let a = self.number(&a, chunk, ip)?;
        let b = self.number(&b, chunk, ip)?;

        self.stack.push(Value::Bool(operation(a, b)));
        Ok(())
    }

    fn normalize_index(index: i64, length: usize) -> Option<usize> {
        let length = i64::try_from(length).ok()?;

        let index = if index < 0 {
            length.checked_add(index)?
        } else {
            index
        };

        if index < 0 || index >= length {
            None
        } else {
            Some(index as usize)
        }
    }

    fn take_arguments(
        &mut self,
        count: usize,
        chunk: &Chunk,
        ip: usize,
    ) -> Result<Vec<Value>, DamnError> {
        if self.stack.len() < count {
            return Err(self.error(chunk, ip, "Not enough function arguments"));
        }

        let start = self.stack.len() - count;
        Ok(self.stack.drain(start..).collect())
    }

    fn call_builtin(
        &self,
        name: &str,
        args: Vec<Value>,
        chunk: &Chunk,
        ip: usize,
    ) -> Result<Value, DamnError> {
        match name {
            "int" if args.len() == 1 => {
                let value = args[0].to_integer().map_err(|e| {
                    self.error(chunk, ip, &e)
                })?;

                Ok(Value::Int(value))
            }

            "float" if args.len() == 1 => {
                let value = args[0].to_number().map_err(|e| {
                    self.error(chunk, ip, &e)
                })?;

                Ok(Value::Float(value))
            }

            "str" if args.len() == 1 => {
                Ok(Value::String(args[0].display()))
            }

            "len" if args.len() == 1 => {
                let length = match &args[0] {
                    Value::String(s) => s.chars().count(),
                    Value::List(v) => v.len(),
                    other => {
                        return Err(self.error(
                            chunk,
                            ip,
                            &format!("len() does not support {}", other.type_name()),
                        ));
                    }
                };

                let length = i64::try_from(length).map_err(|_| {
                    self.error(chunk, ip, "Length is too large")
                })?;

                Ok(Value::Int(length))
            }

            "range" => self.builtin_range(args, chunk, ip),

            "input" if args.is_empty() => {
                let mut input = String::new();

                io::stdin().read_line(&mut input).map_err(|e| {
                    self.error(chunk, ip, &format!("Input error: {}", e))
                })?;

                while input.ends_with('\n') || input.ends_with('\r') {
                    input.pop();
                }

                Ok(Value::String(input))
            }

            "int" | "float" | "str" | "len" | "input" | "range" => {
                Err(self.error(chunk, ip, &format!(
                    "Invalid arguments for {}()",
                    name
                )))
            }

            _ => Err(self.error(
                chunk,
                ip,
                &format!("Unknown function '{}'", name),
            )),
        }
    }

    fn builtin_range(
        &self,
        args: Vec<Value>,
        chunk: &Chunk,
        ip: usize,
    ) -> Result<Value, DamnError> {
        if args.is_empty() || args.len() > 3 {
            return Err(self.error(chunk, ip, "range() expects 1 to 3 arguments"));
        }

        let values: Vec<i64> = args.iter()
            .map(|v| v.to_integer().map_err(|e| {
                self.error(chunk, ip, &e)
            }))
            .collect::<Result<_, _>>()?;

        let (start, end, step) = match values.as_slice() {
            [end] => (0, *end, 1),
            [start, end] => (*start, *end, 1),
            [start, end, step] => (*start, *end, *step),
            _ => unreachable!(),
        };

        if step == 0 {
            return Err(self.error(chunk, ip, "range() step cannot be zero"));
        }

        let mut result = Vec::new();
        let mut current = start;

        while if step > 0 {
            current < end
        } else {
            current > end
        } {
            if result.len() >= 100_000 {
                return Err(self.error(chunk, ip, "range() exceeds maximum size"));
            }

            result.push(Value::Int(current));

            current = current.checked_add(step).ok_or_else(|| {
                self.error(chunk, ip, "range() integer overflow")
            })?;
        }

        Ok(Value::List(result))
    }
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}
