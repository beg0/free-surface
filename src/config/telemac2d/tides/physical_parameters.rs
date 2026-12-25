//! # Config entries for section Telemac2d / tides / physical_parameters
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct PhysicalParameters {
    pub tide_generating_force: bool,
}

impl PhysicalParameters {
    /// Create a PhysicalParameters from a [casfile]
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
    /// let cfg = PhysicalParameters::try_from_config(casfile).unwrap();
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
        let tide_generating_force_key = String::from("TIDE GENERATING FORCE");
        let tide_generating_force_config =
            config
                .get(&tide_generating_force_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: tide_generating_force_key,
                })?;
        let tide_generating_force = bool::try_from(tide_generating_force_config)?;

        Ok(Self {
            tide_generating_force,
        })
    }
}
