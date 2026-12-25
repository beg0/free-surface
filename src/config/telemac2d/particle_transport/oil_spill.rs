//! # Config entries for section Telemac2d / particle_transport / oil_spill
use crate::config::configvalue::{ConfigImportErrors, ConfigValue};
use std::collections::HashMap;

pub struct OilSpill {
    pub oil_spill_model: bool,
    pub oil_spill_steering_file: String,
}

impl OilSpill {
    /// Create a OilSpill from a [casfile]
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
    /// let cfg = OilSpill::try_from_config(casfile).unwrap();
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
        let oil_spill_model_key = String::from("OIL SPILL MODEL");
        let oil_spill_model_config =
            config
                .get(&oil_spill_model_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: oil_spill_model_key,
                })?;
        let oil_spill_model = bool::try_from(oil_spill_model_config)?;
        let oil_spill_steering_file_key = String::from("OIL SPILL STEERING FILE");
        let oil_spill_steering_file_config =
            config
                .get(&oil_spill_steering_file_key)
                .ok_or(ConfigImportErrors::MissingValue {
                    key: oil_spill_steering_file_key,
                })?;
        let oil_spill_steering_file = String::try_from(oil_spill_steering_file_config)?;

        Ok(Self {
            oil_spill_model,
            oil_spill_steering_file,
        })
    }
}
