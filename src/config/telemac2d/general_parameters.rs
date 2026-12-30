//! # Config entries for section Telemac2d / general_parameters
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub mod location;
pub mod time;
use location::Location;
use time::Time;

#[derive(Debug)]
pub struct GeneralParameters {
    pub debugger: i64,
    pub location: Location,
    pub time: Time,
}

impl GeneralParameters {
    /// Create a GeneralParameters from a [casfile]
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
    /// let cfg = GeneralParameters::try_from_config(casfile).unwrap();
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
        let debugger_key = String::from("DEBUGGER");
        let debugger = if let Some(debugger_config) = config.get(&debugger_key) {
            i64::try_from(debugger_config)?
        } else {
            0_i64
        };
        let location = Location::try_from_config(config)?;
        let time = Time::try_from_config(config)?;

        Ok(Self {
            debugger,
            location,
            time,
        })
    }
}
