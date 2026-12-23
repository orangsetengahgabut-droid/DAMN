use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use crate::errors::DamnError;
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, DamnError> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            if self.matches(&TokenKind::Newline) {
                self.advance();
                continue;
            }

            statements.push(self.statement()?);
        }

        Ok(statements)
    }

    fn statement(&mut self) -> Result<Stmt, DamnError> {
        if self.matches(&TokenKind::Let) {
            return self.variable(false);
        }

        if self.matches(&TokenKind::Const) {
            return self.variable(true);
        }

        if self.matches(&TokenKind::Print) {
            self.advance();
            self.consume(&TokenKind::LeftParen, "Butuh '(' setelah print")?;
            let value = self.expression()?;
            self.consume(&TokenKind::RightParen, "Butuh ')' setelah print")?;
            self.end_statement()?;
            return Ok(Stmt::Print(value));
        }

        if self.matches(&TokenKind::If) {
            return self.if_statement();
        }

        if self.matches(&TokenKind::While) {
            return self.while_statement();
        }

        if self.matches(&TokenKind::For) {
            return self.for_statement();
        }

        if self.matches(&TokenKind::Def) {
            return self.function_statement();
        }

        if self.matches(&TokenKind::Return) {
            self.advance();

            let value = if self.matches(&TokenKind::Newline)
                || self.matches(&TokenKind::Dedent)
                || self.is_at_end()
            {
                None
            } else {
                Some(self.expression()?)
            };

            self.end_statement()?;
            return Ok(Stmt::Return(value));
        }

        if let TokenKind::Identifier(name) = self.peek().kind.clone() {
            if self.check_next(&TokenKind::Equal) {
                self.advance();
                self.advance();

                let value = self.expression()?;
                self.end_statement()?;

                return Ok(Stmt::Assign { name, value });
            }
        }

        let expression = self.expression()?;
        self.end_statement()?;

        Ok(Stmt::Expression(expression))
    }

    fn variable(&mut self, is_const: bool) -> Result<Stmt, DamnError> {
        self.advance();

        let name = match self.advance().kind.clone() {
            TokenKind::Identifier(name) => name,
            _ => return self.error("Nama variabel tidak valid"),
        };

        self.consume(&TokenKind::Equal, "Butuh '=' setelah nama variabel")?;

        let value = self.expression()?;
        self.end_statement()?;

        Ok(Stmt::Let {
            name,
            value,
            is_const,
        })
    }

    fn if_statement(&mut self) -> Result<Stmt, DamnError> {
        self.advance();

        let condition = self.expression()?;
        let body = self.block()?;

        let mut elif_branches = Vec::new();

        while self.matches(&TokenKind::Elif) {
            self.advance();

            let condition = self.expression()?;
            let body = self.block()?;

            elif_branches.push((condition, body));
        }

        let else_body = if self.matches(&TokenKind::Else) {
            self.advance();
            Some(self.block()?)
        } else {
            None
        };

        Ok(Stmt::If {
            condition,
            body,
            elif_branches,
            else_body,
        })
    }

    fn while_statement(&mut self) -> Result<Stmt, DamnError> {
        self.advance();

        let condition = self.expression()?;
        let body = self.block()?;

        Ok(Stmt::While { condition, body })
    }

    fn for_statement(&mut self) -> Result<Stmt, DamnError> {
        self.advance();

        let variable = match self.advance().kind.clone() {
            TokenKind::Identifier(name) => name,
            _ => return self.error("Butuh nama variabel setelah for"),
        };

        self.consume(&TokenKind::In, "Butuh 'in' setelah variabel")?;

        let iterable = self.expression()?;
        let body = self.block()?;

        Ok(Stmt::For {
            variable,
            iterable,
            body,
        })
    }

    fn function_statement(&mut self) -> Result<Stmt, DamnError> {
        self.advance();

        let name = match self.advance().kind.clone() {
            TokenKind::Identifier(name) => name,
            _ => return self.error("Nama fungsi tidak valid"),
        };

        self.consume(&TokenKind::LeftParen, "Butuh '(' setelah nama fungsi")?;

        let mut parameters = Vec::new();

        if !self.matches(&TokenKind::RightParen) {
            loop {
                match self.advance().kind.clone() {
                    TokenKind::Identifier(name) => parameters.push(name),
                    _ => return self.error("Parameter tidak valid"),
                }

                if !self.matches(&TokenKind::Comma) {
                    break;
                }

                self.advance();
            }
        }

        self.consume(&TokenKind::RightParen, "Butuh ')' setelah parameter")?;

        let body = self.block()?;

        Ok(Stmt::Function {
            name,
            parameters,
            body,
        })
    }

    fn block(&mut self) -> Result<Vec<Stmt>, DamnError> {
        self.consume(&TokenKind::Colon, "Butuh ':' sebelum blok")?;
        self.consume(&TokenKind::Newline, "Butuh baris baru setelah ':'")?;
        self.consume(&TokenKind::Indent, "Butuh indentasi setelah ':'")?;

        let mut statements = Vec::new();

        while !self.matches(&TokenKind::Dedent) && !self.is_at_end() {
            if self.matches(&TokenKind::Newline) {
                self.advance();
                continue;
            }

            statements.push(self.statement()?);
        }

        self.consume(&TokenKind::Dedent, "Blok belum ditutup")?;

        Ok(statements)
    }

    fn expression(&mut self) -> Result<Expr, DamnError> {
        self.or()
    }

    fn or(&mut self) -> Result<Expr, DamnError> {
        let mut expr = self.and()?;

        while self.matches(&TokenKind::Or) {
            self.advance();
            let right = self.and()?;

            expr = self.binary_expr(expr, BinaryOp::Or, right);
        }

        Ok(expr)
    }

    fn and(&mut self) -> Result<Expr, DamnError> {
        let mut expr = self.equality()?;

        while self.matches(&TokenKind::And) {
            self.advance();
            let right = self.equality()?;

            expr = self.binary_expr(expr, BinaryOp::And, right);
        }

        Ok(expr)
    }

    fn equality(&mut self) -> Result<Expr, DamnError> {
        let mut expr = self.comparison()?;

        loop {
            let operator = match self.peek().kind {
                TokenKind::EqualEqual => BinaryOp::Equal,
                TokenKind::BangEqual => BinaryOp::NotEqual,
                _ => break,
            };

            self.advance();
            let right = self.comparison()?;

            expr = self.binary_expr(expr, operator, right);
        }

        Ok(expr)
    }

    fn comparison(&mut self) -> Result<Expr, DamnError> {
        let mut expr = self.term()?;

        loop {
            let operator = match self.peek().kind {
                TokenKind::Greater => BinaryOp::Greater,
                TokenKind::GreaterEqual => BinaryOp::GreaterEqual,
                TokenKind::Less => BinaryOp::Less,
                TokenKind::LessEqual => BinaryOp::LessEqual,
                _ => break,
            };

            self.advance();
            let right = self.term()?;

            expr = self.binary_expr(expr, operator, right);
        }

        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr, DamnError> {
        let mut expr = self.factor()?;

        loop {
            let operator = match self.peek().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Subtract,
                _ => break,
            };

            self.advance();
            let right = self.factor()?;

            expr = self.binary_expr(expr, operator, right);
        }

        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr, DamnError> {
        let mut expr = self.unary()?;

        loop {
            let operator = match self.peek().kind {
                TokenKind::Star => BinaryOp::Multiply,
                TokenKind::Slash => BinaryOp::Divide,
                _ => break,
            };

            self.advance();
            let right = self.unary()?;

            expr = self.binary_expr(expr, operator, right);
        }

        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, DamnError> {
        if self.matches(&TokenKind::Minus) {
            self.advance();

            return Ok(Expr::Unary {
                operator: UnaryOp::Negate,
                operand: Box::new(self.unary()?),
            });
        }

        if self.matches(&TokenKind::Not) {
            self.advance();

            return Ok(Expr::Unary {
                operator: UnaryOp::Not,
                operand: Box::new(self.unary()?),
            });
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, DamnError> {
        let token = self.advance().clone();

        match token.kind {
            TokenKind::Number(value) => Ok(Expr::Number(value)),
            TokenKind::String(value) => Ok(Expr::String(value)),
            TokenKind::True => Ok(Expr::Bool(true)),
            TokenKind::False => Ok(Expr::Bool(false)),
            TokenKind::Null => Ok(Expr::Null),

            TokenKind::Identifier(name) => {
                self.finish_call(name)
            }

            TokenKind::Input => {
                self.finish_call("input".to_string())
            }

            TokenKind::LeftParen => {
                let expr = self.expression()?;

                self.consume(&TokenKind::RightParen, "Butuh ')'")?;

                Ok(expr)
            }

            TokenKind::LeftBracket => {
                let mut items = Vec::new();

                if !self.matches(&TokenKind::RightBracket) {
                    loop {
                        items.push(self.expression()?);

                        if !self.matches(&TokenKind::Comma) {
                            break;
                        }

                        self.advance();
                    }
                }

                self.consume(&TokenKind::RightBracket, "Butuh ']'")?;

                Ok(Expr::List(items))
            }

            _ => Err(DamnError::new(
                "Ekspresi tidak valid",
                token.line,
                token.column,
            )),
        }
    }

    fn finish_call(&mut self, name: String) -> Result<Expr, DamnError> {
        if !self.matches(&TokenKind::LeftParen) {
            return Ok(Expr::Variable(name));
        }

        self.advance();

        let mut arguments = Vec::new();

        if !self.matches(&TokenKind::RightParen) {
            loop {
                arguments.push(self.expression()?);

                if !self.matches(&TokenKind::Comma) {
                    break;
                }

                self.advance();
            }
        }

        self.consume(&TokenKind::RightParen, "Butuh ')' setelah argumen")?;

        Ok(Expr::Call { name, arguments })
    }

    fn binary_expr(&self, left: Expr, operator: BinaryOp, right: Expr) -> Expr {
        Expr::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    fn end_statement(&mut self) -> Result<(), DamnError> {
        if self.matches(&TokenKind::Newline) {
            self.advance();
            Ok(())
        } else if self.matches(&TokenKind::Dedent) || self.is_at_end() {
            Ok(())
        } else {
            self.error("Akhir pernyataan tidak valid")
        }
    }

    fn consume(&mut self, kind: &TokenKind, message: &str) -> Result<(), DamnError> {
        if self.matches(kind) {
            self.advance();
            Ok(())
        } else {
            self.error(message)
        }
    }

    fn check_next(&self, kind: &TokenKind) -> bool {
        self.tokens
            .get(self.current + 1)
            .map(|token| {
                std::mem::discriminant(&token.kind)
                    == std::mem::discriminant(kind)
            })
            .unwrap_or(false)
    }

    fn matches(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(&self.peek().kind)
            == std::mem::discriminant(kind)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current.min(self.tokens.len() - 1)]
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }

        &self.tokens[self.current - 1]
    }

    fn is_at_end(&self) -> bool {
        self.matches(&TokenKind::Eof)
    }

    fn error<T>(&self, message: &str) -> Result<T, DamnError> {
        let token = self.peek();

        Err(DamnError::new(
            message,
            token.line,
            token.column,
        ))
    }
}
