//! # Position within a text file
use std::fmt;

/// A line and column position in a text file.
/// Line numbers start at 1. A column of 0 means no specific column is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct CursorPos {
    line: usize,
    column: usize,
}

impl CursorPos {
    #[must_use]
    pub fn new(line: usize, column: usize) -> Self {
        Self { line, column }
    }

    /// Line number, starting at 1
    #[must_use]
    pub fn line(&self) -> usize {
        self.line
    }

    /// Column number, starting at 1. 0 if not set
    #[must_use]
    pub fn column(&self) -> usize {
        self.column
    }

    /// Check if a CursorPos represent a valid position in a file
    #[must_use]
    pub fn is_valid_pos(&self) -> bool {
        self.line > 0 && self.column > 0
    }
}

// fmt::Display
impl fmt::Display for CursorPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.column == 0 {
            write!(f, "{}", self.line)
        } else {
            write!(f, "{}:{}", self.line, self.column)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let cursor = CursorPos::new(3, 4);
        assert_eq!(cursor.line(), 3);
        assert_eq!(cursor.column(), 4);
        assert!(cursor.is_valid_pos());
    }

    #[test]
    fn default_is_invalid() {
        let default = CursorPos::default();
        assert!(!default.is_valid_pos());
    }
}
