//! # Config entries for section Telemac2d / coupling / tomawac
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct Tomawac {
    pub coupling_period_for_tomawac: i64,
    pub tomawac_steering_file: String,
}

impl Tomawac {
    /// Create a Tomawac from a [casfile]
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
    /// let cfg = Tomawac::try_from_config(casfile).unwrap();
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
        let coupling_period_for_tomawac_key = String::from("COUPLING PERIOD FOR TOMAWAC");
        let coupling_period_for_tomawac_config = config
            .get(&coupling_period_for_tomawac_key)
            .ok_or(ConfigImportErrors::MissingValue {
                key: coupling_period_for_tomawac_key,
            })?;
        let coupling_period_for_tomawac = i64::try_from(coupling_period_for_tomawac_config)?;
        let tomawac_steering_file_key = String::from("TOMAWAC STEERING FILE");
        let tomawac_steering_file_config =
            config
                .get(&tomawac_steering_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: tomawac_steering_file_key,
                })?;
        let tomawac_steering_file = String::try_from(tomawac_steering_file_config)?;

        Ok(Self {
            coupling_period_for_tomawac,
            tomawac_steering_file,
        })
    }
}
