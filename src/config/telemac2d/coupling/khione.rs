//! # Config entries for section Telemac2d / coupling / khione
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Khione {
    pub khione_steering_file: String,
}

impl Khione {
    /// Create a Khione from a [casfile]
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
    /// let cfg = Khione::try_from_config(casfile).unwrap();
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
        let khione_steering_file_key = String::from("KHIONE STEERING FILE");
        let khione_steering_file_config =
            config
                .get(&khione_steering_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: khione_steering_file_key,
                })?;
        let khione_steering_file = String::try_from(khione_steering_file_config)?;

        Ok(Self {
            khione_steering_file,
        })
    }
}
