
use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use super::value::Value;

use super::{Chunk, Instruction};

pub struct Compiler {
    chunk: Chunk,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            chunk: Chunk::new(),
        }
    }

    pub fn compile(mut self, statements: &[Stmt]) -> Result<Chunk, String> {
        for statement in statements {
            self.compile_stmt(statement)?;
        }

        self.emit(Instruction::Halt);
        Ok(self.chunk)
    }

    fn emit(&mut self, instruction: Instruction) -> usize {
        // AST saat ini belum menyimpan lokasi sumber.
        self.chunk.write(instruction, 0)
    }

    fn emit_constant(&mut self, value: Value) {
        let index = self.chunk.add_constant(value);
        self.emit(Instruction::Constant(index));
    }

    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Let {
                name,
                value,
                is_const,
            } => {
                self.compile_expr(value)?;
                self.emit(Instruction::DefineGlobal {
                    name: name.clone(),
                    is_const: *is_const,
                });
            }

            Stmt::Assign { name, value } => {
                self.compile_expr(value)?;
                self.emit(Instruction::SetGlobal(name.clone()));
            }

            Stmt::Print(expr) => {
                self.compile_expr(expr)?;
                self.emit(Instruction::Print);
            }

            Stmt::Expression(expr) => {
                self.compile_expr(expr)?;
                self.emit(Instruction::Pop);
            }

            Stmt::If {
                condition,
                body,
                elif_branches,
                else_body,
            } => {
                let mut end_jumps = Vec::new();

                self.compile_expr(condition)?;
                let false_jump =
                    self.emit(Instruction::JumpIfFalse(usize::MAX));

                self.emit(Instruction::Pop);

                for statement in body {
                    self.compile_stmt(statement)?;
                }

                end_jumps.push(self.emit(Instruction::Jump(usize::MAX)));
                self.chunk.patch_jump(false_jump, self.chunk.code.len())
                    .map_err(|e| e.to_string())?;

                self.emit(Instruction::Pop);

                for (elif_condition, elif_body) in elif_branches {
                    self.compile_expr(elif_condition)?;

                    let next_branch =
                        self.emit(Instruction::JumpIfFalse(usize::MAX));

                    self.emit(Instruction::Pop);

                    for statement in elif_body {
                        self.compile_stmt(statement)?;
                    }

                    end_jumps.push(
                        self.emit(Instruction::Jump(usize::MAX))
                    );

                    self.chunk.patch_jump(
                        next_branch,
                        self.chunk.code.len(),
                    ).map_err(|e| e.to_string())?;

                    self.emit(Instruction::Pop);
                }

                if let Some(else_body) = else_body {
                    for statement in else_body {
                        self.compile_stmt(statement)?;
                    }
                }

                let end = self.chunk.code.len();

                for jump in end_jumps {
                    self.chunk.patch_jump(jump, end)
                        .map_err(|e| e.to_string())?;
                }
            }

            Stmt::While { condition, body } => {
                let loop_start = self.chunk.code.len();

                self.compile_expr(condition)?;

                let exit_jump =
                    self.emit(Instruction::JumpIfFalse(usize::MAX));

                self.emit(Instruction::Pop);

                for statement in body {
                    self.compile_stmt(statement)?;
                }

                self.emit(Instruction::Loop(loop_start));

                self.chunk.patch_jump(
                    exit_jump,
                    self.chunk.code.len(),
                ).map_err(|e| e.to_string())?;

                self.emit(Instruction::Pop);
            }

            Stmt::Return(value) => {
                if let Some(expr) = value {
                    self.compile_expr(expr)?;
                } else {
                    self.emit(Instruction::Null);
                }

                self.emit(Instruction::Return);
            }

            Stmt::For { .. } => {
                return Err(
                    "DVM compiler: for-loop requires iterator instructions"
                        .into()
                );
            }

            Stmt::Function { .. } => {
                return Err(
                    "DVM compiler: function definitions are not supported yet"
                        .into()
                );
            }
        }

        Ok(())
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(), String> {
        match expr {
            Expr::Number(number) => {
                if !number.is_finite() {
                    return Err("Invalid numeric literal".into());
                }

                if number.fract() == 0.0
                    && *number >= i64::MIN as f64
                    && *number < 9223372036854775808.0
                {
                    self.emit_constant(Value::Int(*number as i64));
                } else {
                    self.emit_constant(Value::Float(*number));
                }
            }

            Expr::String(value) => {
                self.emit_constant(Value::String(value.clone()));
            }

            Expr::Bool(true) => {
                self.emit(Instruction::True);
            }

            Expr::Bool(false) => {
                self.emit(Instruction::False);
            }

            Expr::Null => {
                self.emit(Instruction::Null);
            }

            Expr::Variable(name) => {
                self.emit(Instruction::GetGlobal(name.clone()));
            }

            Expr::List(elements) => {
                for element in elements {
                    self.compile_expr(element)?;
                }

                self.emit(Instruction::BuildList(elements.len()));
            }

            Expr::Index { object, index } => {
                self.compile_expr(object)?;
                self.compile_expr(index)?;
                self.emit(Instruction::Index);
            }

            Expr::Call { name, arguments } => {
                for argument in arguments {
                    self.compile_expr(argument)?;
                }

                self.emit(Instruction::Call {
                    name: name.clone(),
                    argument_count: arguments.len(),
                });
            }

            Expr::Unary { operator, operand } => {
                self.compile_expr(operand)?;

                match operator {
                    UnaryOp::Negate => {
                        self.emit(Instruction::Negate);
                    }
                    UnaryOp::Not => {
                        self.emit(Instruction::Not);
                    }
                }
            }

            Expr::Binary {
                left,
                operator,
                right,
            } => {
                self.compile_expr(left)?;
                self.compile_expr(right)?;

                let instruction = match operator {
                    BinaryOp::Add => Instruction::Add,
                    BinaryOp::Subtract => Instruction::Subtract,
                    BinaryOp::Multiply => Instruction::Multiply,
                    BinaryOp::Divide => Instruction::Divide,
                    BinaryOp::Equal => Instruction::Equal,
                    BinaryOp::NotEqual => Instruction::NotEqual,
                    BinaryOp::Less => Instruction::Less,
                    BinaryOp::Greater => Instruction::Greater,
                    BinaryOp::LessEqual => Instruction::LessEqual,
                    BinaryOp::GreaterEqual => Instruction::GreaterEqual,

                    BinaryOp::And | BinaryOp::Or => {
                        return Err(
                            "Short-circuit operators need dedicated jump compilation"
                                .into()
                        );
                    }
                };

                self.emit(instruction);
            }
        }

        Ok(())
    }
}

impl Default for Compiler {
    fn default() -> Self {
        Self::new()
    }
}
