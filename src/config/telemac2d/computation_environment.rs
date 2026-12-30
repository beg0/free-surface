//! # Config entries for section Telemac2d / computation_environment
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod initialization;
pub mod output_files;
pub mod restart;
use initialization::Initialization;
use output_files::OutputFiles;
use restart::Restart;

#[derive(Debug)]
pub struct ComputationEnvironment {
    pub initialization: Initialization,
    pub output_files: OutputFiles,
    pub restart: Restart,
}

impl ComputationEnvironment {
    /// Create a ComputationEnvironment from a [casfile]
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
    /// let cfg = ComputationEnvironment::try_from_config(casfile).unwrap();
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
        let initialization = Initialization::try_from_config(config)?;
        let output_files = OutputFiles::try_from_config(config)?;
        let restart = Restart::try_from_config(config)?;

        Ok(Self {
            initialization,
            output_files,
            restart,
        })
    }
}
