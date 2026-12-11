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

use super::{CursorPos, TextLocalisation, TextSpan, UNKNOWN_FILE};

/// A localisation in a text file
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TextLoc {
    /// Filename if any, an empty string otherwise
    filename: Arc<PathBuf>,

    /// Position in the file
    pos: CursorPos,
}

/// Keeps only the start position. The end position is discarded.
impl From<TextSpan> for TextLoc {
    fn from(span: TextSpan) -> Self {
        Self {
            filename: Arc::clone(span.filename_arc()),
            pos: span.start_pos(),
        }
    }
}

// Impl From with filename
//------------------------

impl<P: AsRef<Path>> From<(P, usize)> for TextLoc {
    fn from((filename, line): (P, usize)) -> Self {
        Self::from((filename, line, 0))
    }
}

impl<P: AsRef<Path>> From<(P, usize, usize)> for TextLoc {
    fn from((filename, line, column): (P, usize, usize)) -> Self {
        Self {
            filename: Arc::new(PathBuf::from(filename.as_ref())),
            pos: CursorPos::new(line, column),
        }
    }
}

impl From<(Arc<PathBuf>, CursorPos)> for TextLoc {
    fn from((filename, pos): (Arc<PathBuf>, CursorPos)) -> Self {
        Self { filename, pos }
    }
}

// Impl From without filename
//---------------------------

impl From<usize> for TextLoc {
    fn from(line: usize) -> Self {
        Self {
            filename: Arc::new(PathBuf::new()),
            pos: CursorPos::new(line, 0),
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
        s.serialize_field("line", &self.pos.line())?;
        s.serialize_field("column", &self.pos.column())?;
        s.end()
    }
}

impl TextLocalisation for TextLoc {
    fn filename_arc(&self) -> &Arc<PathBuf> {
        &self.filename
    }

    fn start_pos(&self) -> CursorPos {
        self.pos
    }

    fn end_pos(&self) -> CursorPos {
        self.pos // A location ends where it starts
    }

    fn clone_with_line_col(&self, line: usize, column: usize) -> Self {
        assert!(
            line != 0 || column == 0,
            "Column must be null if line is null"
        );
        Self {
            filename: Arc::clone(&self.filename),
            pos: CursorPos::new(line, column),
        }
    }
}
