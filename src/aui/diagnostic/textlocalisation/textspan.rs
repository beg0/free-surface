//! # Text localisation
//!
//! [TextSpan] define a range in a text file
//!
use std::convert::AsRef;
use std::convert::From;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::ser::SerializeStruct;

use super::{CursorPos, TextLoc, TextLocalisation, UNKNOWN_FILE};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct TextSpan {
    /// Filename if any, an empty string otherwise
    filename: Arc<PathBuf>,

    /// Start of the range
    start: CursorPos,

    /// End of the range
    end: CursorPos,
}

impl From<TextLoc> for TextSpan {
    fn from(loc: TextLoc) -> Self {
        let start = loc.start_pos();
        let end = start;
        Self {
            filename: Arc::clone(loc.filename_arc()),
            start,
            end,
        }
    }
}

// Impl From with filename
//------------------------

impl<P: AsRef<Path>> From<(P, usize)> for TextSpan {
    fn from((filename, line): (P, usize)) -> Self {
        Self::from((filename, line, 0))
    }
}

impl<P: AsRef<Path>> From<(P, usize, usize)> for TextSpan {
    fn from((filename, line, column): (P, usize, usize)) -> Self {
        let pos = CursorPos::new(line, column);
        Self {
            filename: Arc::new(PathBuf::from(filename.as_ref())),
            start: pos,
            end: pos,
        }
    }
}

impl From<(Arc<PathBuf>, CursorPos, CursorPos)> for TextSpan {
    fn from((filename, start, end): (Arc<PathBuf>, CursorPos, CursorPos)) -> Self {
        Self {
            filename,
            start,
            end,
        }
    }
}

// Impl From without filename
//---------------------------

impl From<usize> for TextSpan {
    fn from(line: usize) -> Self {
        let pos = CursorPos::new(line, 0);
        Self {
            filename: Arc::new(PathBuf::new()),
            start: pos,
            end: pos,
        }
    }
}

impl TextSpan {
    #[must_use]
    pub fn new(start: CursorPos, end: CursorPos) -> Self {
        Self {
            filename: Arc::new(PathBuf::new()),
            start,
            end,
        }
    }

    /// Start location of the range
    #[must_use]
    pub fn start(&self) -> CursorPos {
        self.start
    }

    /// End position of the range
    #[must_use]
    pub fn end(&self) -> CursorPos {
        self.end
    }

    /// Clone and set the range on the same line
    #[must_use]
    pub fn clone_with_range(&self, start_column: usize, end_column: usize) -> Self {
        assert!(end_column >= start_column);
        self.clone_with_full_range(self.line(), start_column, self.line(), end_column)
    }

    /// Clone and set the range on the same line
    #[must_use]
    pub fn clone_with_line_range(
        &self,
        line: usize,
        start_column: usize,
        end_column: usize,
    ) -> Self {
        assert!(end_column >= start_column);
        self.clone_with_full_range(line, start_column, line, end_column)
    }

    /// Clone and set the range on 2 differnet lines
    #[must_use]
    pub fn clone_with_full_range(
        &self,
        start_line: usize,
        start_column: usize,
        end_line: usize,
        end_column: usize,
    ) -> Self {
        assert!(end_line >= start_line);
        assert!((end_line > start_line) || (end_column >= start_column));

        Self {
            filename: Arc::clone(&self.filename),
            start: CursorPos::new(start_line, start_column),
            end: CursorPos::new(end_line, end_column),
        }
    }

    pub fn to_textloc(&self) -> TextLoc {
        TextLoc::from((self.filename.clone(), self.start))
    }
}

impl TextLocalisation for TextSpan {
    fn filename_arc(&self) -> &Arc<PathBuf> {
        &self.filename
    }

    fn start_pos(&self) -> CursorPos {
        self.start
    }

    fn end_pos(&self) -> CursorPos {
        self.end
    }

    /// A location ends where it starts
    fn clone_with_line_col(&self, line: usize, column: usize) -> Self {
        assert!(
            line != 0 || column == 0,
            "Column must be null if line is null"
        );
        let pos = CursorPos::new(line, column);
        Self {
            filename: Arc::clone(&self.filename),
            start: pos,
            end: pos,
        }
    }
}

impl fmt::Display for TextSpan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let native_filename = self.filename.as_os_str();

        let filename = if native_filename.is_empty() {
            String::from(UNKNOWN_FILE)
        } else {
            format!("{}", native_filename.display())
        };

        // e.g. "file.txt:3:5-7:10"
        write!(f, "{}:{}-{}", filename, self.start, self.end,)
    }
}

impl serde::Serialize for TextSpan {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut s = serializer.serialize_struct("TextSpan", 5)?;
        s.serialize_field("filename", self.filename())?;
        s.serialize_field("start_line", &self.line())?;
        s.serialize_field("start_column", &self.column())?;
        s.serialize_field("end_line", &self.end_line())?;
        s.serialize_field("end_column", &self.end_column())?;
        s.end()
    }
}
