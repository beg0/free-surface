// #! Render text parsing diagnostics to a terminal

use std::io::Write;
use std::path::PathBuf;

use super::super::collector::Severity;
use super::super::collector::{DiagnosticLocation, Diagnostics};
use super::super::textlocalisation::{CursorPos, TextLocalisation};

use crate::t;
use anstyle::{AnsiColor, Effects, Style};

use super::DiagnosticsRenderer;

/// How to colorize some part of the output
struct Palette {
    pub textloc: Style,
    pub error: Style,
    pub warning: Style,
    pub hint: Style,
}

impl Palette {
    /// Full color palette
    fn colored() -> Self {
        Self {
            textloc: Style::new().effects(Effects::BOLD),
            error: Style::new()
                .fg_color(Some(AnsiColor::Red.into()))
                .effects(Effects::BOLD),
            warning: Style::new()
                .fg_color(Some(AnsiColor::Magenta.into()))
                .effects(Effects::BOLD),
            hint: Style::new()
                .fg_color(Some(AnsiColor::Cyan.into()))
                .effects(Effects::BOLD),
        }
    }

    /// Get the style associated to a severity
    fn severity_to_style(&self, severity: &Severity) -> &Style {
        match severity {
            Severity::Error => &self.error,
            Severity::Warning => &self.warning,
            Severity::Hint => &self.hint,
        }
    }
}

/// Render Text Parser Diagnostics to a terminal
///
/// The output format is similar to what GCC diagnostics
/// may output.
/// This is both human-readable & machine readable.
///
/// It output colorized text. Use [anstream::AutoStream]
/// to filter colors if needed.
///
pub struct TerminalDiagnosticsRenderer<W: Write> {
    writer: W,
}

impl<W: Write> DiagnosticsRenderer for TerminalDiagnosticsRenderer<W> {
    fn render(&mut self, diagnostics: &Diagnostics) -> Result<(), std::io::Error> {
        let palette = Palette::colored();

        for d in diagnostics.all() {
            let severity_style = palette.severity_to_style(&d.severity);
            match &d.loc {
                DiagnosticLocation::Filename(_) | DiagnosticLocation::TextLoc(_) => {
                    palette.textloc.write_to(&mut self.writer)?;
                    write!(self.writer, "{}:", d.loc)?;
                    palette.textloc.write_reset_to(&mut self.writer)?;
                }
                DiagnosticLocation::TextSpan(span) => {
                    palette.textloc.write_to(&mut self.writer)?;
                    write!(self.writer, "{}:", span.to_textloc())?;
                    palette.textloc.write_reset_to(&mut self.writer)?;
                }
                DiagnosticLocation::None => {}
            }
            write!(self.writer, " ")?;

            let label = match d.severity {
                Severity::Error => "diag-label-error",
                Severity::Warning => "diag-label-warning",
                Severity::Hint => "diag-label-hint",
            };

            severity_style.write_to(&mut self.writer)?;
            write!(self.writer, "{}:", t!(label))?;
            severity_style.write_reset_to(&mut self.writer)?;

            writeln!(self.writer, " {}", d.message)?;

            // Now printing source
            // First, try to retreive start/stop position of the diagnostic; and it's associated
            // filename (if any)
            let (start, end, filename) = match &d.loc {
                DiagnosticLocation::TextLoc(loc) => {
                    (loc.start_pos(), loc.end_pos(), loc.filename())
                }
                DiagnosticLocation::TextSpan(span) => {
                    (span.start_pos(), span.end_pos(), span.filename())
                }
                _ => (CursorPos::default(), CursorPos::default(), &PathBuf::new()),
            };

            // If we got a position (or a range), let's print it (if we have the source)
            if start.line() > 0 {
                let is_pos = start.line() > 0 && start.column() > 0;
                let is_range = is_pos
                    && (end.line() > start.line()
                        || (end.line() == start.line() && end.column() > start.column()));

                if let Some(all_lines) = diagnostics.source_lines(filename) {
                    let lines = all_lines
                        .enumerate()
                        .skip(start.line() - 1)
                        .take(end.line() - start.line() + 1);
                    for (line_idx, line_content) in lines {
                        writeln!(self.writer, " {}", line_content)?;

                        let line_number = line_idx + 1;

                        // First line (single pos or range)
                        if line_number == start.line() && start.column() > 0 {
                            //FIXME: start.column() is the number of (unicode) characters since the
                            // begining of the line, if there are characters that render on more than
                            // one column (such as 界, which render on 2 columns)
                            // Same issue with end.column()
                            // Use crate `unicode-width` for that.
                            write!(self.writer, " {}", " ".repeat(start.column() - 1))?;
                            severity_style.write_to(&mut self.writer)?;
                            write!(self.writer, "^")?;

                            // single line range
                            if line_number == end.line() && end.column() > start.column() {
                                write!(
                                    self.writer,
                                    "{}^",
                                    "~".repeat(end.column() - start.column() - 1)
                                )?;
                            }
                            // multi lines range
                            else if end.line() > start.line() && end.column() > 0 {
                                write!(
                                    self.writer,
                                    "{}",
                                    "~".repeat(line_content.chars().count() - start.column())
                                )?;
                            }
                            severity_style.write_reset_to(&mut self.writer)?;
                            writeln!(self.writer)?;
                        }
                        // end line in case of multiline range
                        else if line_number == end.line() && end.column() > 0 {
                            write!(self.writer, " ")?;
                            severity_style.write_to(&mut self.writer)?;
                            write!(self.writer, "{}^", "~".repeat(end.column() - 1))?;
                            severity_style.write_reset_to(&mut self.writer)?;
                            writeln!(self.writer)?;
                        }
                        // between first line & end line in multiline range
                        else if is_range {
                            write!(self.writer, " ")?;
                            severity_style.write_to(&mut self.writer)?;
                            write!(self.writer, "{}", "~".repeat(line_content.chars().count()))?;
                            severity_style.write_reset_to(&mut self.writer)?;
                            writeln!(self.writer)?;
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

impl<W: Write> TerminalDiagnosticsRenderer<W> {
    pub fn new(w: W) -> Self {
        Self { writer: w }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::aui::diagnostic::collector::Diagnostics;
    use crate::aui::diagnostic::textlocalisation::{TextLoc, TextSpan};

    const FILE_WITH_ERROR: &str = "corrupted_file.txt";
    const ERROR_LINE: usize = 666;

    const FILE_WITH_WARNING: &str = "strange_file.txt";
    const WARNING_LINE: usize = 42;

    const FILE_WITH_HINT: &str = "no_clue_file.txt";
    const HINT_LINE: usize = 777;

    #[derive(fluent_message::FluentMessage)]
    #[fluent(id = "test-error-message")]
    struct TestErrorMessage();

    #[derive(fluent_message::FluentMessage)]
    #[fluent(id = "test-warning-message")]
    struct TestWarningMessage();

    #[derive(fluent_message::FluentMessage)]
    #[fluent(id = "test-hint-message")]
    struct TestHintMessage();

    fn sample_diagnostics() -> Diagnostics {
        let mut diagnostics = Diagnostics::default();
        diagnostics
            .error(TestErrorMessage())
            .with_textloc(TextLoc::from((FILE_WITH_ERROR, ERROR_LINE)));
        diagnostics
            .warning(TestWarningMessage())
            .with_textloc(TextLoc::from((FILE_WITH_WARNING, WARNING_LINE)));
        diagnostics
            .hint(TestHintMessage())
            .with_textloc(TextLoc::from((FILE_WITH_HINT, HINT_LINE)));
        diagnostics
    }

    fn sample_diagnostics_with_source(source: &str) -> Diagnostics {
        let mut start = CursorPos::default();
        let mut end = CursorPos::default();

        for (line_idx, content) in source.lines().enumerate() {
            if let Some(column_idx) = content
                .find("BEGIN")
                .map(|idx| content[..idx].chars().count())
            {
                start = CursorPos::new(line_idx + 1, column_idx + 1);
            }
            if let Some(column_idx) = content
                .find("END")
                .map(|idx| content[..idx].chars().count())
            {
                end = CursorPos::new(line_idx + 1, column_idx + "END".len());
            }
        }

        let mut diagnostics = Diagnostics::default();
        let diag = diagnostics.error(TestErrorMessage());

        if start != CursorPos::default() {
            let filename = Arc::new(PathBuf::from(FILE_WITH_ERROR));
            if end != CursorPos::default() {
                diag.with_textspan(TextSpan::new(filename, start, end));
            } else {
                diag.with_textloc(TextLoc::new(filename, start));
            }
        }
        diagnostics.add_source(FILE_WITH_ERROR, source);

        diagnostics
    }

    #[test]
    fn basic() {
        let mut buf = Vec::with_capacity(128);

        let mut render = TerminalDiagnosticsRenderer::new(&mut buf);

        let diagnostics = sample_diagnostics();
        render.render(&diagnostics).expect("can't render msg");

        #[allow(clippy::drop_non_drop)]
        drop(render);

        let printed = String::from_utf8(buf).expect("Render generated non-utf8 char");

        let lines: Vec<&str> = printed.lines().collect();

        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with(
            format!(
                "\x1b[1m{}:{}:\x1b[0m \x1b[1m\x1b[31m{}:\x1b[0m ",
                FILE_WITH_ERROR, ERROR_LINE, "error"
            )
            .as_str()
        ));
        assert!(lines[0].contains("test-error-message"));
        assert!(lines[1].starts_with(
            format!(
                "\x1b[1m{}:{}:\x1b[0m \x1b[1m\x1b[35m{}:\x1b[0m ",
                FILE_WITH_WARNING, WARNING_LINE, "warning"
            )
            .as_str()
        ));
        assert!(lines[1].contains("test-warning-message"));
        assert!(lines[2].starts_with(
            format!(
                "\x1b[1m{}:{}:\x1b[0m \x1b[1m\x1b[36m{}:\x1b[0m ",
                FILE_WITH_HINT, HINT_LINE, "hint"
            )
            .as_str()
        ));
        assert!(lines[2].contains("test-hint-message"));
    }

    #[test]
    fn no_diagnostics_renders_empty_string() {
        let mut buf = Vec::new();
        let mut render = TerminalDiagnosticsRenderer::new(&mut buf);

        let diagnostics = Diagnostics::default();
        render
            .render(&diagnostics)
            .expect("can't render diagnostics");

        #[allow(clippy::drop_non_drop)]
        drop(render);

        let printed = String::from_utf8(buf).expect("Render generated non-utf8 char");
        assert!(printed.is_empty());
    }

    #[test]
    fn diagnostic_with_source() {
        let source = indoc::indoc! {
        "Lorem ipsum dolor sit amet consectetur
            adipiscing elit. BEGIN Sit amet consectetur
            adipiscing elit quisque faucibus ex." };
        let mut buf = Vec::with_capacity(128);

        let mut render = TerminalDiagnosticsRenderer::new(&mut buf);

        let diagnostics = sample_diagnostics_with_source(source);
        render.render(&diagnostics).expect("can't render msg");

        #[allow(clippy::drop_non_drop)]
        drop(render);

        let printed = String::from_utf8(buf).expect("Render generated non-utf8 char");

        let mut lines = printed.lines();
        let first_line = lines.next().expect("first line missing");
        let next_lines: Vec<&str> = lines.collect();

        // assert_eq!(lines.len(), 3);
        assert!(first_line.starts_with(
            format!(
                "\x1b[1m{}:{}:{}:\x1b[0m \x1b[1m\x1b[31m{}:\x1b[0m ",
                FILE_WITH_ERROR, 2, 18, "error"
            )
            .as_str()
        ));
        assert_eq!(
            next_lines,
            vec![
                " adipiscing elit. BEGIN Sit amet consectetur",
                "                  \x1b[1m\x1b[31m^\x1b[0m"
            ]
        );
    }

    #[test]
    fn diagnostic_with_source_single_line_range() {
        let source = indoc::indoc! {
        "Lorem ipsum dolor sit amet consectetur adipiscing
            elit. ¯\\_(ツ)_/¯ BEGIN Sit amet consectetur END adipiscing elit
            quisque faucibus ex. Adipiscing elit quisque faucibus
            ex sapien vitae pellentesque."};
        let mut buf = Vec::with_capacity(128);

        let mut render = TerminalDiagnosticsRenderer::new(&mut buf);

        let diagnostics = sample_diagnostics_with_source(source);
        render.render(&diagnostics).expect("can't render msg");

        #[allow(clippy::drop_non_drop)]
        drop(render);

        let printed = String::from_utf8(buf).expect("Render generated non-utf8 char");

        let mut lines = printed.lines();
        let first_line = lines.next().expect("first line missing");
        let next_lines: Vec<&str> = lines.collect();

        assert!(first_line.starts_with(
            format!(
                "\x1b[1m{}:{}:{}:\x1b[0m \x1b[1m\x1b[31m{}:\x1b[0m ",
                FILE_WITH_ERROR, 2, 17, "error"
            )
            .as_str()
        ));
        assert_eq!(
            next_lines,
            vec![
                " elit. ¯\\_(ツ)_/¯ BEGIN Sit amet consectetur END adipiscing elit",
                "                 \x1b[1m\x1b[31m^~~~~~~~~~~~~~~~~~~~~~~~~~~~~^\x1b[0m",
            ]
        );
    }

    #[test]
    fn diagnostic_with_source_multi_line_range() {
        let source = indoc::indoc! {
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit,
            sed do « BEGIN eiusmod tempor incididunt ut labore et dolore
            magna aliqua. Très bien ! Ut enim ad minim veniam, quis nostrud
            exercitation ullamco laboris. évoilà END » nisi ut aliquip ex ea
            commodo consequat."};
        let mut buf = Vec::with_capacity(128);

        let mut render = TerminalDiagnosticsRenderer::new(&mut buf);

        let diagnostics = sample_diagnostics_with_source(source);
        render.render(&diagnostics).expect("can't render msg");

        #[allow(clippy::drop_non_drop)]
        drop(render);

        let printed = String::from_utf8(buf).expect("Render generated non-utf8 char");

        let mut lines = printed.lines();
        let first_line = lines.next().expect("first line missing");
        let next_lines: Vec<&str> = lines.collect();

        // assert_eq!(lines.len(), 3);
        assert!(first_line.starts_with(
            format!(
                "\x1b[1m{}:{}:{}:\x1b[0m \x1b[1m\x1b[31m{}:\x1b[0m ",
                FILE_WITH_ERROR, 2, 10, "error"
            )
            .as_str()
        ));
        assert_eq!(
            next_lines,
            vec![
                " sed do « BEGIN eiusmod tempor incididunt ut labore et dolore",
                "          \x1b[1m\x1b[31m^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\x1b[0m",
                " magna aliqua. Très bien ! Ut enim ad minim veniam, quis nostrud",
                " \x1b[1m\x1b[31m~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\x1b[0m",
                " exercitation ullamco laboris. évoilà END » nisi ut aliquip ex ea",
                " \x1b[1m\x1b[31m~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~^\x1b[0m"
            ]
        );
    }
}
