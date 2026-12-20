//! # Location of a diagnostic within a text file
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod cursorpos;
mod textloc;
mod textspan;

pub use cursorpos::CursorPos;
pub use textloc::TextLoc;
pub use textspan::TextSpan;

pub const UNKNOWN_FILE: &str = "<unknown>";

/// Common API for anything that localises a position or a range in a text file.
pub trait TextLocalisation: Sized {
    /// Shared filename
    fn filename_arc(&self) -> &Arc<PathBuf>;

    /// Start position
    fn start_pos(&self) -> CursorPos;

    /// End position. Equal to the start position for a single location
    fn end_pos(&self) -> CursorPos;

    /// Get the filename associated with this position
    #[must_use]
    fn filename(&self) -> &PathBuf {
        self.filename_arc()
    }

    /// Get the line number associated with this position
    ///
    /// Line numbers starts at 1. a 0 means anywhere in the file
    /// For range, this is the line number of the begining of the range.
    #[must_use]
    fn line(&self) -> usize {
        self.start_pos().line()
    }

    /// Get the column in the line associated with this position
    ///
    /// 0 means no specific column is specified. It can be the full line or anywhere
    /// on the line.
    /// For range, this is the column number of the begining of the range.
    #[must_use]
    fn column(&self) -> usize {
        self.start_pos().column()
    }

    /// End line number, starting at 1
    #[must_use]
    fn end_line(&self) -> usize {
        self.end_pos().line()
    }

    /// End column number, starting at 1. 0 if not set
    #[must_use]
    fn end_column(&self) -> usize {
        self.end_pos().column()
    }

    /// Clone and set the line number, resetting the column to 0
    #[must_use]
    fn clone_with_line(&self, line: usize) -> Self {
        self.clone_with_line_col(line, 0)
    }

    /// Clone and set the line and column numbers
    #[must_use]
    fn clone_with_line_col(&self, line: usize, column: usize) -> Self;

    /// Clone and add an offset to the line number, resetting the column to 0
    #[must_use]
    fn clone_with_line_offset(&self, line_offset: usize) -> Self {
        self.clone_with_line_col(self.line() + line_offset, 0)
    }

    /// Clone and add an offset to the line number, setting the column
    #[must_use]
    fn clone_with_line_offset_col(&self, line_offset: usize, column: usize) -> Self {
        self.clone_with_line_col(self.line() + line_offset, column)
    }

    /// Clone and set the column number
    #[must_use]
    fn clone_with_col(&self, column: usize) -> Self {
        self.clone_with_line_col(self.line(), column)
    }
}

/// Trait for converting a filename to an `Arc<PathBuf>`
pub trait ToSmartPathBuf {
    fn to_arc(self) -> Arc<PathBuf>;
}

impl ToSmartPathBuf for Arc<PathBuf> {
    fn to_arc(self) -> Arc<PathBuf> {
        self
    }
}

impl ToSmartPathBuf for &Arc<PathBuf> {
    fn to_arc(self) -> Arc<PathBuf> {
        self.clone()
    }
}

macro_rules! impl_to_arc {
    ($($t:ty),* $(,)?) => {
        $(
            impl ToSmartPathBuf for $t {
                fn to_arc(self) -> Arc<PathBuf> {
                    Arc::new(PathBuf::from(self))
                }
            }
        )*
    };
}
impl_to_arc!(PathBuf, &Path, &PathBuf, &str, String, &String, OsString, &OsStr);
