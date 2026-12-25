//! # Config entries for section Telemac2d / coupling / gaia
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Gaia {
    pub gaia_steering_file: String,
}

impl Gaia {
    /// Create a Gaia from a [casfile]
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
    /// let cfg = Gaia::try_from_config(casfile).unwrap();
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
        let gaia_steering_file_key = String::from("GAIA STEERING FILE");
        let gaia_steering_file_config =
            config
                .get(&gaia_steering_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: gaia_steering_file_key,
                })?;
        let gaia_steering_file = String::try_from(gaia_steering_file_config)?;

        Ok(Self { gaia_steering_file })
    }
}
