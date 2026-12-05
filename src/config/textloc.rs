//! # Text localisation
//!
//! [TextLoc] stores a position in a text file
//!

use std::convert::AsRef;
use std::convert::From;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::ser::SerializeStruct;

pub const UNKNOWN_FILE: &str = "<unknown>";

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

/// A localisation in a text file
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TextLoc {
    /// Filename if any, an empty string otherwise
    filename: Arc<PathBuf>,

    /// Position in the file
    pos: CursorPos,
}

// Impl From with filename
//------------------------

impl<P: AsRef<Path>> From<(P, usize)> for TextLoc {
    fn from((filename, line): (P, usize)) -> Self {
        Self {
            filename: Arc::new(PathBuf::from(filename.as_ref())),
            pos: CursorPos { line, column: 0 },
        }
    }
}

impl<P: AsRef<Path>> From<(P, usize, usize)> for TextLoc {
    fn from((filename, line, column): (P, usize, usize)) -> Self {
        Self {
            filename: Arc::new(PathBuf::from(filename.as_ref())),
            pos: CursorPos { line, column },
        }
    }
}

// Impl From without filename
//---------------------------

impl From<usize> for TextLoc {
    fn from(line: usize) -> Self {
        Self {
            filename: Arc::new(PathBuf::new()),
            pos: CursorPos { line, column: 0 },
        }
    }
}

// fmt::Display
impl fmt::Display for TextLoc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let native_filename = self.filename.as_os_str();

        let filename = if native_filename.is_empty() {
            String::from(UNKNOWN_FILE)
        } else {
            format!("{}", native_filename.display())
        };

        write!(f, "{}:{}", filename, self.pos)
    }
}

impl serde::Serialize for TextLoc {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut s = serializer.serialize_struct("TextLoc", 3)?;
        s.serialize_field("filename", self.filename())?;
        s.serialize_field("line", &self.pos.line)?;
        s.serialize_field("column", &self.pos.column)?;
        s.end()
    }
}

impl TextLoc {
    /// Clone this TextLoc and modify the line number
    #[allow(dead_code)]
    #[must_use]
    pub fn clone_with_line(&self, line: usize) -> TextLoc {
        TextLoc {
            filename: Arc::clone(&self.filename),
            pos: CursorPos { line, column: 0 },
        }
    }

    /// Clone this [TextLoc] and modify the line number
    #[allow(dead_code)]
    #[must_use]
    pub fn clone_with_line_col(&self, line: usize, column: usize) -> TextLoc {
        TextLoc {
            filename: Arc::clone(&self.filename),
            pos: CursorPos { line, column },
        }
    }
    /// Clone this [TextLoc] and add an offset to the line number
    #[allow(dead_code)]
    #[must_use]
    pub fn clone_with_line_offset(&self, line_offset: usize) -> TextLoc {
        TextLoc {
            filename: Arc::clone(&self.filename),
            pos: CursorPos {
                line: self.line() + line_offset,
                column: 0,
            },
        }
    }

    /// Clone this [TextLoc] and add an offset to the line number
    #[allow(dead_code)]
    #[must_use]
    pub fn clone_with_line_offset_col(&self, line_offset: usize, column: usize) -> TextLoc {
        TextLoc {
            filename: Arc::clone(&self.filename),
            pos: CursorPos {
                line: self.line() + line_offset,
                column,
            },
        }
    }

    /// Clone this [TextLoc] and set the column number
    #[allow(dead_code)]
    #[must_use]
    pub fn clone_with_col(&self, column: usize) -> TextLoc {
        TextLoc {
            filename: Arc::clone(&self.filename),
            pos: CursorPos {
                line: self.line(),
                column,
            },
        }
    }

    /// Get the filename associated with this position
    #[allow(dead_code)]
    #[must_use]
    pub fn filename(&self) -> &PathBuf {
        #[allow(clippy::explicit_auto_deref)]
        &*self.filename
    }

    /// Get the line number associated with this position
    /// Line numbers starts at 1. a 0 means anywhere in the file
    #[allow(dead_code)]
    #[must_use]
    pub fn line(&self) -> usize {
        self.pos.line
    }

    /// Get the column in the line associated with this position
    /// 0 means no specific column is specified. It can be the full line or anywhere
    /// on the line.
    #[allow(dead_code)]
    #[must_use]
    pub fn column(&self) -> usize {
        self.pos.column
    }
}
