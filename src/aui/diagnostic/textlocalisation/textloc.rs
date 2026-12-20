//! # Text localisation
//!
//! [TextLoc] stores a position in a text file
//!

use std::convert::From;
use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use serde::ser::SerializeStruct;

use super::{CursorPos, TextLocalisation, TextSpan, ToSmartPathBuf, UNKNOWN_FILE};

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

impl<P: ToSmartPathBuf> From<P> for TextLoc {
    fn from(filename: P) -> Self {
        Self {
            filename: filename.to_arc(),
            pos: CursorPos::default(),
        }
    }
}

impl<P: ToSmartPathBuf> From<(P, usize)> for TextLoc {
    fn from((filename, line): (P, usize)) -> Self {
        Self::new(filename, CursorPos::new(line, 0))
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

impl TextLoc {
    #[must_use]
    pub fn new<T: ToSmartPathBuf>(filename: T, pos: CursorPos) -> Self {
        Self {
            filename: filename.to_arc(),
            pos,
        }
    }
}
