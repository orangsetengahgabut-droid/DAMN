use crate::errors::DamnError;
use crate::token::{Token, TokenKind};

pub struct Lexer {
    source: String,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.to_string(),
        }
    }

    pub fn tokenize(&self) -> Result<Vec<Token>, DamnError> {
        let mut tokens = Vec::new();
        let mut indent_stack = vec![0usize];

        for (line_index, raw_line) in self.source.lines().enumerate() {
            let line = line_index + 1;
            let spaces = raw_line.chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .map(|c| if c == '\t' { 4 } else { 1 })
                .sum::<usize>();

            let content = raw_line.trim_start_matches([' ', '\t']);

            if content.is_empty() || content.starts_with('#') {
                continue;
            }

            let current = *indent_stack.last().unwrap();

            if spaces > current {
                indent_stack.push(spaces);
                tokens.push(Token {
                    kind: TokenKind::Indent,
                    line,
                    column: 1,
                });
            } else if spaces < current {
                while spaces < *indent_stack.last().unwrap() {
                    indent_stack.pop();
                    tokens.push(Token {
                        kind: TokenKind::Dedent,
                        line,
                        column: 1,
                    });
                }

                if spaces != *indent_stack.last().unwrap() {
                    return Err(DamnError::new(
                        "Indentation tidak konsisten",
                        line,
                        1,
                    ));
                }
            }

            let chars: Vec<char> = content.chars().collect();
            let mut i = 0;

            while i < chars.len() {
                let c = chars[i];

                if c.is_whitespace() {
                    i += 1;
                    continue;
                }

                if c == '#' {
                    break;
                }

                let column = i + spaces + 1;

                if c.is_ascii_digit() {
                    let start = i;

                    while i < chars.len()
                        && (chars[i].is_ascii_digit() || chars[i] == '.')
                    {
                        i += 1;
                    }

                    let number: String = chars[start..i].iter().collect();

                    let value = number.parse::<f64>().map_err(|_| {
                        DamnError::new("Angka tidak valid", line, column)
                    })?;

                    tokens.push(Token {
                        kind: TokenKind::Number(value),
                        line,
                        column,
                    });

                    continue;
                }

                if c == '"' {
                    i += 1;
                    let mut value = String::new();
                    let mut closed = false;

                    while i < chars.len() {
                        match chars[i] {
                            '"' => {
                                closed = true;
                                i += 1;
                                break;
                            }
                            '\\' => {
                                i += 1;

                                if i >= chars.len() {
                                    break;
                                }

                                match chars[i] {
                                    'n' => value.push('\n'),
                                    't' => value.push('\t'),
                                    '"' => value.push('"'),
                                    '\\' => value.push('\\'),
                                    other => value.push(other),
                                }

                                i += 1;
                            }
                            ch => {
                                value.push(ch);
                                i += 1;
                            }
                        }
                    }

                    if !closed {
                        return Err(DamnError::new(
                            "String belum ditutup",
                            line,
                            column,
                        ));
                    }

                    tokens.push(Token {
                        kind: TokenKind::String(value),
                        line,
                        column,
                    });

                    continue;
                }

                if c.is_ascii_alphabetic() || c == '_' {
                    let start = i;

                    while i < chars.len()
                        && (chars[i].is_ascii_alphanumeric() || chars[i] == '_')
                    {
                        i += 1;
                    }

                    let word: String = chars[start..i].iter().collect();

                    let kind = match word.as_str() {
                        "let" => TokenKind::Let,
                        "const" => TokenKind::Const,
                        "true" => TokenKind::True,
                        "false" => TokenKind::False,
                        "null" => TokenKind::Null,
                        "print" => TokenKind::Print,
                        "input" => TokenKind::Input,
                        "if" => TokenKind::If,
                        "elif" => TokenKind::Elif,
                        "else" => TokenKind::Else,
                        "while" => TokenKind::While,
                        "for" => TokenKind::For,
                        "in" => TokenKind::In,
                        "def" => TokenKind::Def,
                        "return" => TokenKind::Return,
                        "and" => TokenKind::And,
                        "or" => TokenKind::Or,
                        "not" => TokenKind::Not,
                        _ => TokenKind::Identifier(word),
                    };

                    tokens.push(Token { kind, line, column });
                    continue;
                }

                let (kind, advance) = match c {
                    '+' => (TokenKind::Plus, 1),
                    '-' => (TokenKind::Minus, 1),
                    '*' => (TokenKind::Star, 1),
                    '/' => (TokenKind::Slash, 1),
                    '(' => (TokenKind::LeftParen, 1),
                    ')' => (TokenKind::RightParen, 1),
                    '[' => (TokenKind::LeftBracket, 1),
                    ']' => (TokenKind::RightBracket, 1),
                    ':' => (TokenKind::Colon, 1),
                    ',' => (TokenKind::Comma, 1),
                    '=' if chars.get(i + 1) == Some(&'=') =>
                        (TokenKind::EqualEqual, 2),
                    '=' => (TokenKind::Equal, 1),
                    '!' if chars.get(i + 1) == Some(&'=') =>
                        (TokenKind::BangEqual, 2),
                    '<' if chars.get(i + 1) == Some(&'=') =>
                        (TokenKind::LessEqual, 2),
                    '<' => (TokenKind::Less, 1),
                    '>' if chars.get(i + 1) == Some(&'=') =>
                        (TokenKind::GreaterEqual, 2),
                    '>' => (TokenKind::Greater, 1),
                    _ => {
                        return Err(DamnError::new(
                            format!("Karakter tidak dikenal: '{}'", c),
                            line,
                            column,
                        ));
                    }
                };

                tokens.push(Token { kind, line, column });
                i += advance;
            }

            tokens.push(Token {
                kind: TokenKind::Newline,
                line,
                column: raw_line.len() + 1,
            });
        }

        while indent_stack.len() > 1 {
            indent_stack.pop();

            tokens.push(Token {
                kind: TokenKind::Dedent,
                line: self.source.lines().count() + 1,
                column: 1,
            });
        }

        tokens.push(Token {
            kind: TokenKind::Eof,
            line: self.source.lines().count() + 1,
            column: 1,
        });

        Ok(tokens)
    }
}
