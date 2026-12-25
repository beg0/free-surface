//! # Config entries for section Telemac2d / hydraulic_structures / breaches
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Breaches {
    pub breach: bool,
    pub breaches_data_file: String,
    pub initial_widths_of_breaches: bool,
}

impl Breaches {
    /// Create a Breaches from a [casfile]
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
    /// let cfg = Breaches::try_from_config(casfile).unwrap();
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
        let breach_key = String::from("BREACH");
        let breach_config = config
            .get(&breach_key)
            .ok_or(ConfigImportErrors::MissingValue { key: breach_key })?;
        let breach = bool::try_from(breach_config)?;
        let breaches_data_file_key = String::from("BREACHES DATA FILE");
        let breaches_data_file_config =
            config
                .get(&breaches_data_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: breaches_data_file_key,
                })?;
        let breaches_data_file = String::try_from(breaches_data_file_config)?;
        let initial_widths_of_breaches_key = String::from("INITIAL WIDTHS OF BREACHES");
        let initial_widths_of_breaches_config = config.get(&initial_widths_of_breaches_key).ok_or(
            ConfigImportErrors::MissingValue {
                key: initial_widths_of_breaches_key,
            },
        )?;
        let initial_widths_of_breaches = bool::try_from(initial_widths_of_breaches_config)?;

        Ok(Self {
            breach,
            breaches_data_file,
            initial_widths_of_breaches,
        })
    }
}
