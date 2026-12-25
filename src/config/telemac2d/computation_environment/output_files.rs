//! # Config entries for section Telemac2d / computation_environment / output_files
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod control_section;
pub mod fourier;
pub mod listing;
pub mod results_files;
use control_section::ControlSection;
use fourier::Fourier;
use listing::Listing;
use results_files::ResultsFiles;

#[derive(Debug)]
pub struct OutputFiles {
    pub control_section: ControlSection,
    pub fourier: Fourier,
    pub listing: Listing,
    pub results_files: ResultsFiles,
}

impl OutputFiles {
    /// Create a OutputFiles from a [casfile]
    ///
    /// # Example
    ///
    /// ```no_run
    /// use free_surface::config::dicofile;
    /// use free_surface::config::casfile;
    ///
    /// let dico = dicofile::parse_file("telemac2d.dico").unwrap();
    /// let cas_parser = casfile::Parser::new(&dico);
    /// let casfile = cas_parser.parse_file("my_study.cas").unwrap();
    ///
    /// let cfg = OutputFiles::try_from_config(casfile).unwrap();
    ///
    /// ```
    ///
    /// # Errors
    ///
    /// If the config struct (or a sub structure) cannot be filled, an error is returned.
    ///
    /// Returns:
    ///  - [ConfigImportErrors::MissingValue] when a mandatory value is missing in `config`
    ///  - [ConfigImportErrors::UnsupportedTypeConversion] when the [ConfigValue] associated
    ///    with a key cannot be converted to the targeted type
    ///  - [ConfigImportErrors::UnsupportedValue] for values out of range in case of enum
    ///
    pub fn try_from_config(
        config: &HashMap<String, ConfigValue>,
    ) -> Result<Self, ConfigImportErrors> {
        let control_section = ControlSection::try_from_config(config)?;
        let fourier = Fourier::try_from_config(config)?;
        let listing = Listing::try_from_config(config)?;
        let results_files = ResultsFiles::try_from_config(config)?;

        Ok(Self {
            control_section,
            fourier,
            listing,
            results_files,
        })
    }
}
