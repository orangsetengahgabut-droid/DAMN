use std::fmt;

#[derive(Debug, Clone)]
pub struct DamnError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl DamnError {
    pub fn new(
        message: impl Into<String>,
        line: usize,
        column: usize,
    ) -> Self {
        Self {
            message: message.into(),
            line,
            column,
        }
    }
}

impl fmt::Display for DamnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "DAMN Error at line {}, column {}: {}",
            self.line,
            self.column,
            self.message
        )
    }
}

impl std::error::Error for DamnError {}
